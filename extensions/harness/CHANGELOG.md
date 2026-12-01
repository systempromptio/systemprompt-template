# Harness changelog

The desktop harness's own release notes. Each `## <version>` section is the body of the GitHub release tagged
`harness-v<version>` (scripts/harness/release/notes.sh prints it) and the notes the in-app updater shows before it
installs that version.

## 0.70.0

### Updates

- The app checks the instance it is signed in to for a newer harness and offers it. The download is checked against
  the size and SHA-256 the instance advertises before anything is installed.
- On Windows the verified installer runs silently, waits for the app to close, keeps the existing install directory
  and your data, and starts the new version. The next launch says which version was installed, or why the update did
  not complete.
- On macOS the new app bundle replaces the old one after its signature is checked. On Linux the new binary replaces
  the running one in place.

### Menu bar

- On macOS the app's commands appear in the system menu bar, grouped the same way as the command palette, with their
  keyboard shortcuts.

### Navigation

- Back and forward commands move through the places you have visited, with keyboard shortcuts and palette entries.
- Every navigation command is listed in the command palette.

### Layouts

- The workspace can be arranged in several layouts, chosen from the command palette or the appearance settings, and
  the choice is remembered between launches.
