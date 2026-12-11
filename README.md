# Tasks

Your ordered task list across every client, in one Squadron page: what to do now and next, each task linked to its Jira tickets, pull requests, pipelines, Chrome tab groups and agents.

## Use

- **Tasks** in the Extensions menu opens the page. Type a title, a Jira key (`ACME-123`) or a link in the field at the top and press Enter to add a task.
- The list is ordered: the first task is **Now**, the others are **Next**. Drag a task to reorder it, so that it becomes the Now task or moves down. Click the title of the Now task to rename it. Finish a task, reopen it from Done, or delete it: every deletion asks "Delete?" first (No, Escape or 4 seconds restores the button).
- Each task has three notes: where it stands, the next step, and who it waits for. Agents can write them too, with the `note` tool, and a page edit of another field never overwrites what an agent wrote.
- **Links**: paste a Jira ticket, a Bitbucket pull request or a pipeline (by its number). They show their live state (status, review, pipeline result) and flag what needs you. A pull request approved, merged or declined, or a failed build or pipeline, counts once in Squadron's Overview, until you open the task. When a site refuses or is unreachable, the link keeps its last known state, marked old, with the error and a button to connect or fix the account. Rename a link or remove it.
- **Agents**: start a New agent in the task's project, or link an agent already running. An agent whose name holds the task's Jira key links itself, and stays off a task once you unlink it. The task shows each agent's state (working, waits for a permission, waits for an answer, idle, archived) and brings it on screen.
- **Follow-ups**: the https pages you check regularly (a Jira board, a status page), grouped by client. A click opens one in your browser, such as Chrome. The pencil in a client's header renames it (a name already in use merges the two), the trash deletes it with its follow-ups, and the small + adds an address to it. Edit, move to another client or remove a follow-up. Every add form has a Cancel button (or Escape).
- **Import from Chrome**: lists your Chrome tab groups under "To sort". Mark a group **Work** to turn it into a task with its tabs as links (a group named `♨ Client` becomes follow-ups of that client), or **Private** to make it disappear for good.

## Accounts

Add them in Settings › Extensions › Tasks (Jira sites and Bitbucket). Without an account for a site, its links show "No account for this site" and everything else works.

- **Jira**: the site (`company.atlassian.net`), your Atlassian email and an API token (not "with scopes").
- **Bitbucket**: the site `api.bitbucket.org`, your Atlassian email and an API token with scopes, app Bitbucket, with the scopes `read:user:bitbucket`, `read:repository:bitbucket`, `read:pullrequest:bitbucket` and `read:pipeline:bitbucket` (read only).

Tokens stay in Squadron's keyring; requests only go to the site of the account.

## Chrome profile

Settings › Extensions › Tasks › Chrome profile folder (default `~/.config/google-chrome/Default`) is the profile whose tab groups are offered. If Chrome has never run there or the folder is wrong, the page says so in one line and the rest works.

`bin/chrome-groups` needs Python 3 and reads Chrome on Linux.

## Privacy

- Until you mark a group Work, the script returns only its Chrome id, its name and an unsalted SHA-256 hash of the name. Its tabs are not read, and its name only goes to the page.
- A Private group keeps only its id and that hash, so it does not come back. Its name and tabs are never stored.
- Pinned tabs and tabs outside any group are never read.
- Everything stays in the extension's state on this machine. Nothing is sent to an agent about a group that is unclassified or Private.

## What it asks Squadron for

- **`./bin/chrome-groups`**: a Python script that reads the newest Chrome session file of the profile above, to list its tab groups. It only reads; it writes nothing and uses no network.
- **`agents: read, activity, show`**: `read` to list the projects and agents (the projects to start agents in, the agents you can link), `activity` for the state of the agents of a task, `show` to bring one on screen.
- **A Jira and Bitbucket account** of your own, as above, for the live state of links; only those hosts are called.
- **The tool `note`** for agents, to record where a task stands.

Needs Squadron 0.84.0 or later.

## Build

```sh
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
cargo test
HOME=$(mktemp -d) python3 -I -m unittest discover -s tests -p 'test_chrome_groups.py'
npm install && node tests/page.mjs
```

The page test runs in Chromium with a fake `window.squadron`; set `CHROME_PATH` to use a local Chromium.

Then in Squadron: Settings › Extensions › Add an extension › A folder on this computer.
