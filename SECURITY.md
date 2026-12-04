# Security policy

## Supported versions

Security fixes are made for the latest release only. Please update to the [latest release](https://github.com/Marduk4all/tiu-astro-magnification/releases/latest) before reporting.

## Reporting a vulnerability

Please **do not open a public issue** for security problems.

Report them privately via GitHub: **Security → Report a vulnerability** in this repository ([direct link](https://github.com/Marduk4all/tiu-astro-magnification/security/advisories/new)).

Helpful information:

- **Version and operating system.**
- **Affected component:** app, command line, a crate, or the release workflow.
- **Steps or a file to reproduce,** for example a setup file that crashes the program or makes it write outside its configuration folder.

You'll get an answer as soon as possible. Once a fix is released, the advisory will be published with credit to you, if you want.

## Scope

TIU Astro Magnification works offline and has no network access. Relevant issues include crashes from crafted setup files, writing to unexpected paths, and problems in the release binaries or build pipeline.
