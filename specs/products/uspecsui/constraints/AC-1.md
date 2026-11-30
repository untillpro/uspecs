# AC-1: Windows only, for now

uspecsui runs on Windows only, for now, on x64.

- upstreams:
  - [USPECSUI]
    - part: README.md, the first paragraph; npm/package.json
- status: approved

Its app is one `.exe` with the Visual C++ runtime linked in, so that it starts on a Windows without the Visual C++ Redistributable.

[USPECSUI]: ../origins/USPECSUI.md
