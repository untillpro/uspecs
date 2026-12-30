//! Update and Restart, UC-14-2b2a: the newest alpha installed off the UI thread by `crate::update`, its steps said in the notification,
//! then the window saved, the build installed started with the same folder and profile, and this one ended.

use std::sync::atomic::{AtomicBool, Ordering};

use super::*;
use crate::update::{self, Failure, Step, Stop};

/// Set by Cancel, read by the update between its steps and the parts of its download.
static STOP: AtomicBool = AtomicBool::new(false);
/// Whether an update runs, so that a second click starts none.
static BUSY: AtomicBool = AtomicBool::new(false);

/// What the thread of the update sends the window: a step, or how it ended.
enum Said {
    Step(Step),
    Done(Result<PathBuf, Failure>),
}

/// Starts the update to the alpha built from `latest`, this one built from `current`.
pub(in crate::app) fn start_update(state: State, saver: Saver, latest: String, current: String) {
    let mut notice = state.notice;
    if BUSY.swap(true, Ordering::SeqCst) {
        // An update cancelled a moment ago that has not stopped yet, e.g. in a read of its download
        if STOP.load(Ordering::SeqCst) {
            let said = "The update cancelled before is still stopping; try again in a moment.".to_string();
            notice.set(Some(Notice::UpdateFailed { latest, current, said, lines: Vec::new(), offer: true }));
        }
        return;
    }
    STOP.store(false, Ordering::SeqCst);
    let (Some(asset), Some(home)) = (update::asset(), update::home()) else {
        BUSY.store(false, Ordering::SeqCst);
        notice.set(Some(failed(latest, current, Failure::NoAlpha)));
        return;
    };
    let release = update::release();
    tracing::info!("Update and Restart: the alpha built from {latest}, from {release}/{asset}, into {}", home.display());
    notice.set(Some(Notice::Updating { latest: latest.clone(), current: current.clone(), step: "Starting".to_string() }));
    let (send, mut said) = tokio::sync::mpsc::unbounded_channel::<Said>();
    std::thread::spawn(move || {
        let stop = Stop { stop: &STOP, deadline: std::time::Instant::now() + update::LIMIT };
        // A panic of the update still ends it, so that Update and Restart is not left busy until the app starts again
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            update::install(&release, &home, asset, &stop, &mut |step| {
                if !matches!(step, Step::Downloading { .. }) {
                    tracing::info!("Update and Restart: {step}");
                }
                let _ = send.send(Said::Step(step));
            })
        }))
        .unwrap_or_else(|_| Err(Failure::Install("the update stopped on an error of uspecsui, which the log tells".to_string())));
        let _ = send.send(Said::Done(done));
    });
    spawn(async move {
        while let Some(said) = said.recv().await {
            match said {
                // A step said after Cancel leaves the notice of the cancel
                Said::Step(_) if STOP.load(Ordering::SeqCst) => {}
                Said::Step(step) => notice.set(Some(Notice::Updating { latest: latest.clone(), current: current.clone(), step: step.to_string() })),
                Said::Done(Ok(build)) => {
                    tracing::info!("Update and Restart: installed {}", build.display());
                    notice.set(Some(Notice::Restarting(latest.clone())));
                    // A moment for the notification to say so, before the window goes
                    tokio::time::sleep(Duration::from_millis(600)).await;
                    if let Err(why) = restart(saver, &build) {
                        BUSY.store(false, Ordering::SeqCst);
                        tracing::warn!("Update and Restart: {why}");
                        notice.set(Some(Notice::UpdateFailed { latest: latest.clone(), current: current.clone(), said: why, lines: Vec::new(), offer: false }));
                    }
                }
                Said::Done(Err(failure)) => {
                    BUSY.store(false, Ordering::SeqCst);
                    tracing::warn!("Update and Restart: {failure:?}");
                    // After Cancel, whatever ended the update, the notice of the cancel stays
                    if !STOP.load(Ordering::SeqCst) {
                        notice.set(Some(failed(latest.clone(), current.clone(), failure)));
                    }
                }
            }
        }
    });
}

/// Stops the update that runs, at its next step or part, and says so at once, as a download may wait a while for its next part.
pub(in crate::app) fn cancel_update(state: State, latest: String, current: String) {
    STOP.store(true, Ordering::SeqCst);
    let mut notice = state.notice;
    notice.set(Some(failed(latest, current, Failure::Cancelled)));
}

/// The notice of an update that installed nothing.
fn failed(latest: String, current: String, failure: Failure) -> Notice {
    let kept = " This window keeps running.";
    let (said, lines, offer) = match failure {
        Failure::NoAlpha => ("There is no alpha of uspecsui for this platform.".to_string(), Vec::new(), false),
        Failure::Download { url, why } => (format!("The alpha could not be downloaded, so nothing is installed.{kept}"), vec![url, why], false),
        Failure::Mismatch { asset, got, expected } => (
            format!("The archive downloaded does not match SHA256SUMS of the release, so nothing is installed.{kept}"),
            vec![format!("{asset}: {got}"), format!("SHA256SUMS: {}", expected.unwrap_or_else(|| "no line for it".to_string()))],
            false,
        ),
        Failure::Install(why) => (format!("The alpha could not be installed.{kept}"), vec![why], false),
        Failure::Cancelled => ("The update is cancelled, so nothing is installed.".to_string(), Vec::new(), true),
        Failure::TimedOut => ("The update took over 5 minutes, and is stopped, so nothing is installed.".to_string(), Vec::new(), true),
    };
    Notice::UpdateFailed { latest, current, said, lines, offer }
}

/// Saves the window, closes the windows of anatomies and of ER diagrams, starts the app of the build installed with the arguments of
/// this run, but `--open`, as the tabs saved open the pages, and ends this run; or says why it did not start.
fn restart(saver: Saver, build: &Path) -> Result<(), String> {
    saver.save();
    crate::anatomy::close_all();
    er::close_all();
    let app = update::app_of(build);
    let mut args = Vec::new();
    let mut given = std::env::args_os().skip(1);
    while let Some(arg) = given.next() {
        if arg == "--open" {
            given.next();
        } else {
            args.push(arg);
        }
    }
    // On Linux an app that lacks a library of the system starts, and ends at once with no window, so it is run first for its version alone
    if cfg!(target_os = "linux") {
        let tried = std::process::Command::new(&app).arg("--version").output();
        let why = match tried {
            Ok(output) if output.status.success() => None,
            Ok(output) => Some(String::from_utf8_lossy(&output.stderr).trim().to_string()),
            Err(error) => Some(error.to_string()),
        };
        if let Some(why) = why {
            return Err(format!("The alpha is installed, but {} did not start: {why}", app.display()));
        }
    }
    match std::process::Command::new(&app).args(&args).spawn() {
        Ok(_) => {
            tracing::info!("Update and Restart: started {}; this run ends", app.display());
            std::process::exit(0);
        }
        Err(error) => Err(format!("The alpha is installed, but {} did not start: {error}", app.display())),
    }
}
