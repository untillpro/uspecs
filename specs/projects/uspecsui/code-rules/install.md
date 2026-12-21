# Install

## Rules

### CR-2: The installer and the update of the app install alike

`install/install.sh` installs an alpha with a shell, and Update and Restart, `src/update.rs`, with the app, which runs without one, so the same install is written twice, in two languages: each writes `~/.uspecsui` as the other does, or the one finds no build that the other installed. A change of either, such as the folder of a build, the hash it is named by, `current`, or which builds are removed, changes the other in the same commit, and the test `install_sh_alike` of `src/update.rs`, which runs both on one release in two homes and compares them, passes.

- status: approved
- when: changing `install/install.sh` or `src/update.rs`
- violation: `install.sh` names the folder of a build by the date, and `src/update.rs` still by the hash; `install_sh_alike` changed to pass, the two homes no longer compared
- fix: the same change in both, in one commit, and `cargo test install_sh_alike`
