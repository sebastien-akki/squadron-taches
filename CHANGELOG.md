## 0.2.0 · 2026-12-11

- Delete a task, from its card or from the Done list: the button asks "Delete?" first, and so does every other deletion (a link, a follow-up, a client).
- Rename a client with the pencil in its header; follow-ups renamed to an existing client join it. A trash icon deletes a client with its follow-ups.
- Add an address to a client with the small "+" in its header instead of a full-width button.
- A Cancel button (or Escape) on every add form: new task, new client, link and address.

## 0.1.1 · 2026-12-11

- Importing from Chrome works when Squadron runs as an AppImage: the script that reads Chrome no longer picks up Squadron's own Python settings.
- When that script cannot start, the page says so and that it needs Python 3, instead of reporting an unreadable Chrome session.

## 0.1.0 · 2026-12-10

- The Tasks page, from the Extensions menu: add a task by a title, a Jira key or a link, keep it in order and rename it from its card.
- An ordered list with the task to do Now on top and the others Next: drag a task to reorder it, finish it, reopen it.
- Three notes per task: where it stands, the next step and who it waits for. An agent linked to the task can write them with the note tool.
- Links with their live state: Jira tickets, Bitbucket pull requests and pipelines. When a site refuses or is unreachable, the last known state stays, marked old, with the error and a button to connect or fix the account.
- A Bitbucket pipeline link is found by its number even when Bitbucket does not return it directly, and an old state shows the time it dates from.
- The Overview counts once each task whose pull request was approved, merged or declined, or whose build or pipeline failed, until you open it.
- Jira and Bitbucket accounts in Settings, with the scopes to copy for the Bitbucket token.
- Agents on a task: start a New agent in the task's project or link one that runs, and see its state. An agent whose name holds the task's Jira key links itself, and stays off once you unlink it.
- Linking an agent to a task moves it away from any other task, so its notes always land in one place.
- Follow-ups: the https pages you check regularly, grouped by client, opened in your browser.
- Import your Chrome tab groups, from the profile folder set in Settings: Work makes a task with its tabs as links, or follow-ups for a ♨ group, Private makes the group disappear for good.
- Until a group is marked Work, the Chrome script returns only its id, its name and a hash of the name; pinned and ungrouped tabs are never read.
- Needs Squadron 0.84.0 or later.
