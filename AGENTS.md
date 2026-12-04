# Agents instructions

uspecs 2, with its scripts, tests, skills, and specifications, is in the branch `main2`. Read its files with `git show main2:<path>`, and work on it in a worktree of its own, `git worktree add <folder> main2`; never switch this checkout to it, as other agents and uspecsui may be reading it.

## General guidelines

- Answer concisely unless explicitly asked for more detail, prefer short examples over long explanations
- Avoid redirecting stderr to /dev/null (`2>/dev/null`); it silences error messages while the exit code still propagates, making failures hard to diagnose. Suppress output only when the command is genuinely expected to fail, and always provide a clear error message on failure instead
- Never commit or push changes unless explicitly requested
- `.agents` is a symlink to `.claude`; ignore `.agents` when searching, indexing, or traversing folders
