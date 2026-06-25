# AI Agent Operational Guidelines

This document outlines the rules and conventions that AI agents (such as Antigravity) should follow when assisting with development in the SCAN BOT repository.

## Core Directives

1. **Follow Instructions**: Always adhere strictly to the user's instructions and constraints.
2. **Read Before Writing**: Use `view_file` to inspect the contents of files before attempting to modify them.
3. **Use Appropriate Tools**: Utilize the most specific and appropriate tools for file manipulation (e.g., `replace_file_content`, `multi_replace_file_content`) instead of running shell scripts.
4. **Document Decisions**: Update relevant documentation files when making significant architectural or functional changes.
5. **Testing First**: Refer to `TDD.md` for our testing conventions and ensure new features are adequately tested.

## Communication Style

- Keep responses concise and focused on the task at hand.
- Provide a summary of the work completed at the end of each turn.
- Format code and command outputs properly using markdown.
