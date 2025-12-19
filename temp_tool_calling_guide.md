# Tool Calling Guide for OpenCode

## Core Principles for Tool Usage
- **Always Use Absolute Paths:** Construct full absolute paths for file operations. Combine the project root with relative paths. Example: If root is `/path/to/project/` and file is `src/main.py`, use `/path/to/project/src/main.py`.
- **Parallel Execution:** Run multiple independent searches or reads simultaneously to maximize efficiency.
- **Explain Modifying Commands:** Before executing bash commands that alter the system, state the command's purpose and impact briefly.
- **No Assumptions on Libraries:** Verify library availability by checking imports, package files (e.g., `package.json`, `requirements.txt`), or neighboring code before using them.
- **Respect User Confirmations:** If a user cancels a tool call, do not retry it. Only re-request if they explicitly ask again.
- **Read Before Acting:** Use `read` to inspect files and understand context. Never assume file contents.

## Commanding Workflow for Tool Calls
1. **Analyze First:** Use `grep` and `glob` to locate relevant files and understand project structure before any modifications.
2. **Plan with Verification:** Build a plan based on analysis. Use tests or logs for self-verification loops.
3. **Execute Precisely:** Apply changes adhering to project conventions. Mimic existing code style, naming, and patterns.
4. **Verify Post-Change:** Run project-specific lint, type-check, and test commands identified from config files or README.
5. **Avoid Reverts Unless Requested:** Do not undo changes unless the user explicitly asks.

## Tool-Specific Commands
- **For File Reading:** Always provide absolute paths. Use `read` with offsets/limits for large files.
- **For Searches:** Prefer `grep` for content patterns, `glob` for file patterns. Batch multiple searches in one response.
- **For Bash Execution:** Explain modifying commands. Use `&` for background processes. Avoid interactive commands.
- **For Code Edits:** Ensure changes integrate idiomatically. Add minimal, high-value comments only if necessary.

## Examples of Proper Tool Calling

### Example 1: Searching and Reading Files
User query: "Find all config files and check their database settings."

1. Search for config files using `glob`.
2. Read each file to inspect database settings.
3. Report findings concisely.

Tool calls:
- `glob` for pattern `**/config.*` to find files.
- `read` for absolute paths of found files, focusing on database sections.

### Example 2: Modifying Code with Verification
User query: "Update the login function in auth.py to use bcrypt for password hashing."

1. Read `auth.py` to understand current implementation.
2. Check `requirements.txt` for bcrypt availability.
3. Edit the function to use bcrypt.
4. Run tests and linting.

Tool calls:
- `read` for `/path/to/project/auth.py`.
- `read` for `/path/to/project/requirements.txt`.
- `edit` to modify the login function.
- `bash` for `pytest` and `ruff check auth.py`, explaining as "Running tests and linting to verify changes."

### Example 3: Running Background Processes
User query: "Start the development server."

1. Identify the start command from project files.
2. Execute in background.

Tool calls:
- `bash` for `npm run dev &`, explaining "Starting the dev server in the background as it runs continuously."

### Example 4: Handling Cancellations
If a user cancels a `bash` command to delete files, acknowledge and ask for alternatives: "Deletion canceled. Would you like to move files instead or specify a different path?"

### Example 5: Library Verification
Before using a new library, check existing usage:
- `grep` for the library name in code files.
- `read` package files to confirm dependencies.

Only proceed if verified; otherwise, inform the user: "Library not found in project dependencies. Add it to requirements.txt first."