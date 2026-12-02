# Chat

A conversation of the analyst with a coding agent, in a tab of the window.

- status: proposed
- type: Entity
- identity: its tab
- fields:
  - agent: string(255), the command that starts the agent over ACP, e.g. `claude-agent-acp` for Claude Code, or `codex-acp` for Codex; one more agent is one more command, in the configuration
  - session?: string(255), the session of the agent, which reopens the chat from the agent's own history
