# Agents instructions

uspecs 2, with its scripts, tests, skills, and specifications, is in the branch `main2`; work on it there.

## General guidelines

- Answer concisely unless explicitly asked for more detail, prefer short examples over long explanations
- Avoid redirecting stderr to /dev/null (`2>/dev/null`); it silences error messages while the exit code still propagates, making failures hard to diagnose. Suppress output only when the command is genuinely expected to fail, and always provide a clear error message on failure instead
- Never commit or push changes unless explicitly requested
- `.agents` is a symlink to `.claude`; ignore `.agents` when searching, indexing, or traversing folders
