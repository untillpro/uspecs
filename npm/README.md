# uspecsui

A viewer of [uspecs](https://github.com/untillpro/uspecs) specifications. Version 0.1.0 opens the folder of a specification and lists its Markdown files by folder, each with its first heading.

Windows only for now; macOS comes next.

## Run

```text
npx uspecsui path/to/spec
```

Or install it:

```text
npm install -g uspecsui
uspecsui path/to/spec
uspecsui --list path/to/spec      print the list, with no window
uspecsui --help
```

It needs Node.js, and WebView2, which Windows 11 has.

Source: <https://github.com/maxim-ge/uspecsui>
