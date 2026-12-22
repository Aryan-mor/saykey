# Security policy

Saykey listens to the keyboard, records the microphone and types into other apps, so security
reports are very welcome.

## Supported versions

Only the [latest release](https://github.com/Aryan-mor/saykey/releases/latest) gets security fixes.

## Reporting a vulnerability

Please do not open a public issue. Use
[private vulnerability reporting](https://github.com/Aryan-mor/saykey/security/advisories/new)
instead.

Include the version, the operating system, the steps to reproduce and what an attacker could gain.
You should get a first answer within a week. This is a spare-time project, so a fix may take longer;
we will keep you informed and credit you in the advisory unless you prefer not to be named.

## What counts

For example: audio or text leaving the computer, dictated text reaching the wrong app or the logs, a
model download accepted without the right SHA-256, or another program using Saykey to type or listen.

To check that a download was built by this repository: `gh attestation verify <file> -R Aryan-mor/saykey`.
