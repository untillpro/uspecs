# R-ARCH-1: Windows, on x64

uspecsui runs on Windows, on x64.

- upstreams:
  - [G-5]
  - [USPECSUI]
    - part: README.md, the first paragraph; npm/package.json
- status: approved

Its app is one `.exe` with the Visual C++ runtime linked in, so that it starts on a Windows without the Visual C++ Redistributable.

[G-5]: ../goals/G-5.md
[USPECSUI]: ../origins/USPECSUI.md
