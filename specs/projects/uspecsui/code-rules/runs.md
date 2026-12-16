# Runs

## Rules

### CR-1: A run for development has a profile of its own

The person who develops uspecsui uses it too, so a run on their files changes their look, their tabs, and their worksets, with nothing to show it. The profile is a scratch folder outside the repository, one per run when two are open at once; a setting or a state to test is written in its `settings.json` or `state.json` before the run, and the log is in its `logs/`. A debug build without `--profile` keeps its files in `uspecsui-dev`, which protects the person, yet the next run starts with what this one left.

- status: approved
- when: running uspecsui, to see a change, to debug, or to take a screenshot
- violation: `uspecsui <spec>` of the installed app to test a change; `~/.config/uspecsui/settings.json` edited to see the dark appearance
- fix: `cargo run -- --profile <scratch folder> <spec>`; `settings.json` written in that folder, or a copy of the person's
