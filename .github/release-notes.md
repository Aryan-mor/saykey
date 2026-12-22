**Early preview for Windows 10 and 11 (64-bit).** Expect rough edges, and please [report them](https://github.com/Aryan-mor/saykey/issues).

1. Download `Saykey-windows-x64-setup.exe` below and run it. It installs for your user only, without administrator rights.
2. The installer is not signed yet, so Windows may show "Windows protected your PC". Choose **More info**, then **Run anyway**.
3. Pick your languages. Saykey downloads their speech models once; after that it works offline.
4. Hold `Ctrl+Win` in any app, speak, and let go.

To check that the file was built by this repository's workflow: `gh attestation verify Saykey-windows-x64-setup.exe -R Aryan-mor/saykey`.
