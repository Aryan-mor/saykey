**Less memory on Windows:** while the dictation bar is hidden, Sayra now keeps less of it in RAM. The updater also no longer depends on a package with a known vulnerability. Version 0.4.0 and later update to this one by themselves.

**Saykey is now Sayra.** If you have Saykey installed, quit it and uninstall it first, then install Sayra: the two would otherwise both answer your shortcut. Sayra takes over your settings, history and downloaded models. macOS and Wayland ask for permission to type again.

**Early preview for Windows, macOS and Linux.** The macOS and Linux versions are new. They pass automated tests, but have had little use on people's own computers, and the Wayland part has not been tried on a real desktop yet. Please [report what breaks](https://github.com/Aryan-mor/sayra/issues).

| System                              | File                                         | Shortcut to hold                                 |
| ----------------------------------- | -------------------------------------------- | ------------------------------------------------ |
| Windows 10 and 11 (64-bit)          | `Sayra-windows-x64-setup.exe`                | `Ctrl+Win`                                       |
| macOS 13 or later (Apple and Intel) | `Sayra-macos-universal.dmg`                  | `Control+Command`                                |
| Linux x64                           | `Sayra-linux-x64.AppImage`, `.deb` or `.rpm` | `Ctrl+Super` (X11), `Ctrl+Super+Space` (Wayland) |

1. Install it. The builds are not signed by a paid certificate yet:
   - Windows may show "Windows protected your PC". Choose **More info**, then **Run anyway**.
   - macOS blocks it the first time. Open System Settings → Privacy & Security and choose **Open Anyway**.
2. Pick your languages out of 73. English is already selected. Sayra downloads the speech models once; after that it works offline.
3. On macOS and on Wayland, allow Sayra to type for you when it asks. After an update, macOS may ask again.
4. Hold the shortcut in any app, speak, and let go.

Sayra updates itself: on Windows and the Linux AppImage in the background, on macOS when you click **Restart and update**. The `.deb` and `.rpm` installs tell you when a new version is out. Turn this off under Settings → Privacy. Version 0.3.0 and older have no updater, so install this one by hand if you use one of those.

To check that a file was built by this repository's workflow: `gh attestation verify <file> -R Aryan-mor/sayra`.
