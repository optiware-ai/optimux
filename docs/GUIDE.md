# Optimux Guide

> **Versions.** The latest release is **v0.6.0**. This guide follows the `main` branch: parts marked *v0.8* (the Studio, autonomy levels, per-project settings, the Italian interface and more) are on `main` but not in a release yet; see *Unreleased* in the [CHANGELOG](https://github.com/optiware-ai/optimux/blob/main/CHANGELOG.md).

## Welcome

Optimux is a coding assistant that runs on your own machine and works on your own projects. You chat with it in the browser; it can read your files, run commands in a terminal (after you approve them, by default), edit code, and remember what it learns about you and each project.

What makes it different is **how it spends money**. Every answer from a language model is billed by the number of tokens (pieces of words) it reads and writes, and models differ a lot in price. Optimux sends each request to the cheapest model that can handle it, keeps prompts small, and shows you exactly what everything costs, so you decide the balance between **cost, speed and reliability**.

The ideas in one minute:

- **Two tiers.** A cheap, fast *Simple* model handles most work. A stronger, more expensive *Complex* model takes over for hard tasks, or when the Simple model gets stuck.
- **The Conductor** is a tiny, cheap call that looks at each new message and decides which tier it needs.
- **The Workspace and its projects.** The Workspace is one folder on your disk; every folder inside it is a project. Commands run inside the active project, and each project has its own memory, chats, costs and budget.
- **Memory** is a few short Markdown files sent with every request so the model knows you and your project.
- **Skills** are reusable instructions you can run with a `/command`.
- **Everything is metered:** every model call is recorded with its tokens, cost and time, and nothing is ever lost when the server restarts. How well real models do real tasks is a separate question: see [docs/evaluations](https://github.com/optiware-ai/optimux/blob/main/docs/evaluations/README.md) for what has been measured.
- **You decide what runs.** By default (*Supervised*) every command and file change waits for your approval; a project can be given more freedom (*Autonomy levels*), and risky commands always ask.

> **Rather watch?** **Dashboard → Video tutorial** (under Help, below Guide) is a film of eight minutes: what the installer prints and where the access token is, the first sign-in, adding a model from zero and testing it, routing, the Workspace, Git and GitHub, a new project (with its starter files) and a first request with its approvals, the cost counter and the thumbs; then the Studio with its files, editor, preview and git pane, and a change asked by right-clicking the page. The **Chapters** under the player jump to each part. It has no sound, the captions above the picture say what happens, and it is in English.
>
> **New here?** Read *Getting started* first, then *The chat screen*. *How to spend less* is the chapter to come back to once you have used Optimux for a few days.

## Getting started

### What you need

- Linux or macOS with **Python 3.10 or newer**.
- An API key for at least one model provider: Google (Gemini), Anthropic (Claude), OpenAI, or a local model through Ollama.
- `git`, and optionally the GitHub CLI `gh` if you want Optimux to create GitHub repositories for new projects.

### Install

One command installs everything, on your own computer or on a server:

```bash
curl -fsSL https://raw.githubusercontent.com/optiware-ai/optimux/main/install.sh | bash
```

It asks **where** you're installing (this computer, or a server reachable from the internet), checks your system, installs what's missing (Python's venv, git, bubblewrap for the sandbox), downloads Optimux into its own virtual environment, and then offers a short setup:

- your **sign-in password** (so you don't need the access token);
- your **Workspace folder** (the folder that holds your projects);
- your first **AI provider**: paste one API key, and Optimux sets up sensible models and routing (and can test the key with one tiny call);
- **GitHub** (optional): it always installs the GitHub CLI (`gh`), even if you skip the rest, and offers to check a token with GitHub, so new projects can get a GitHub repository (see *GitHub*);
- the **sandbox**, and whether Optimux starts by itself when you log in.

Every question can be skipped: each one says where to change it later in the web interface. Passwords and keys are typed hidden, go to Optimux on standard input, and never appear on screen, in arguments or in the install log.

On your own computer, the program goes to `~/.local/share/optimux`, your data to `~/.optimux`, and Optimux listens on `127.0.0.1` only. On a server, see *Running on a server*.

> **Prefer to read it first?** `curl -fsSL https://raw.githubusercontent.com/optiware-ai/optimux/main/install.sh -o install.sh`, read it, then `bash install.sh`. It's plain bash, and nothing runs until the file's last line, so a broken download can't run half of it.

**Options for scripts:** `--local` or `--server`, `--domain NAME` or `--no-domain`, `--name NAME` (another copy on the same server, see *Several people on one server*), `--yes` (accept every default), `--workspace PATH`, `--port N`, `--no-start`, `--update`, `--uninstall`. `bash install.sh --help` lists them.

**Two packages.** `install.sh` installs **the server**: Optimux itself and its web interface. The **terminal client**, `optimux-tui`, is a separate package with its own one-line installer, for the computer you work from (the same one, or another): see *The terminal client*. You can use either, or both at once.

### The optimux command

The installer adds an `optimux` command (on a server, run it with `sudo`):

> **"optimux: command not found" right after installing?** On your own computer the command is in `~/.local/bin`, which a fresh account doesn't have in its PATH until the next login. The installer adds it for new terminals (after asking); in the terminal you installed from, run `export PATH="$HOME/.local/bin:$PATH"` once, or open a new terminal. The final summary of the installer says so when it applies.

| Command | What it does |
|---|---|
| `optimux start`, `stop`, `restart` | Run Optimux, or stop it |
| `optimux status` | Whether it runs and answers, its address, version and folders |
| `optimux logs` | Follow the server's log (Ctrl+C to leave) |
| `optimux open` (also `tunnel`, `browser`) | The address, opened in your browser when there is one. On a server without a domain: the SSH tunnel command to run on your computer. Options: `--local-port N`, `--user NAME`, `--host ADDR`, `--background`, `--ssh-config`, `--quiet` (`optimux open --help`) |
| `optimux port` | The ports in use. `optimux port N` moves Optimux to another port on this machine; `optimux port --local N` sets the port on your computer for the SSH tunnel (`optimux port --help`) |
| `optimux update` | Download the latest version, update its packages, restart, and wait until it answers |
| `optimux version` | The installed version and commit, like `v0.4.0 (5e0673b)`; the same as Dashboard → System |
| `optimux password` | Choose a new password (signs every browser out) |
| `optimux reset-password` | Forget the password and two-step codes |
| `optimux token` | Show the access token |
| `optimux enable-team [name]` | Make the password the first admin of a team (see *Running Optimux for other people*) |
| `optimux disable-team` | Back to a single user; members are signed out and their data stays |
| `optimux github` | Install the GitHub CLI and add (or replace) the GitHub token |
| `optimux uninstall` | Remove Optimux; asks separately before deleting your data. `--yes` removes it without asking and keeps the data |
| `optimux list` | Every copy of Optimux on this server, with its address and whether it runs; `--names` prints only the names, for scripts (see *Several people on one server*) |
| `optimux --name NAME <command>` | Any command above, for another copy: `optimux --name anna status`. Each copy also has its own command, `optimux-anna status` |

Running the installer again offers the same: update, set up again, or uninstall.

### Checking an install

`scripts/smoke-test.py` checks a fresh install end to end without an API key: it starts a fake model on this machine (no network, no cost), adds it, creates a project called `smoke-test`, sends one message, approves the command the model asks for, and checks that it ran. Run it with Optimux's own Python:

```bash
~/.local/share/optimux/.venv/bin/python ~/.local/share/optimux/scripts/smoke-test.py           # your computer
sudo optimux token                                                                             # a server: copy the token, then
/opt/optimux/.venv/bin/python /opt/optimux/scripts/smoke-test.py --token <token>
```

It changes the install (a model, the routing, a key named `OPENAI_API_KEY`, the active project), so use it on a new install or a test machine, then set your real models in Dashboard → Models and Routing. Every change to Optimux runs the same check on fresh Ubuntu 22.04 and 24.04 machines, as a local install and as a server.

**In a container or a VM without a login session** (Docker, a CI runner, `incus exec`), there is no user systemd, so a local install runs Optimux as a background process instead of a service (`optimux status` says *Running (process)*); it doesn't start again after a reboot until you run `optimux start`.

### Installing by hand

If you'd rather set it up yourself (for development, for example):

```bash
git clone https://github.com/optiware-ai/optimux.git
cd optimux
python3 -m venv venv
source venv/bin/activate
pip install -r requirements.txt
uvicorn optimux_backend.main:app --host 127.0.0.1 --port 8000
```

Then open **http://127.0.0.1:8000** in your browser.

> **Keep `--host 127.0.0.1`.** It makes Optimux reachable only from your own machine. To reach it from elsewhere, use an SSH tunnel, or follow *Running on a server* (HTTPS, server mode, a hardened service). Optimux can run commands on your computer, so treat access to it like access to your terminal.

### Signing in

On its first start, the server creates an **access token** and prints it in the terminal:

```
[Optimux] Generated access token (saved to ~/.optimux/secrets.env as OPTIMUX_TOKEN):
    1kz...
```

The first time you open Optimux, the sign-in page asks for this token **once**, to prove you own the server, and lets you choose a **password** (12 characters or more; a few random words work well). From then on you sign in with the password.

- The browser stays signed in for up to **30 days** (14 days without use). The sign-in lives in a cookie that page scripts can't read.
- **The Dashboard remembers where you came from** (*v0.8*): opened from the Studio, its menu says **← Back to Studio** and Esc or the button puts the Studio back as it was, with the same file open.
- **The red power button** (*v0.8*), at the right of the header, at the end of the Studio's bar and at the bottom of the Dashboard's menu, signs you out from anywhere in the app. It asks first, and says so when a reply is running, because signing out stops it.
- **Sign out**, see which browsers are signed in, sign the others out, change the password and turn on **two-step codes** in **Dashboard → System → Sign-in**.
- When another browser signs in, every open Optimux page shows a **New sign-in** notice (browser, address, time) until you dismiss it. If it wasn't you, **Not me: sign out the others**, then change your password. The list of signed-in browsers updates by itself.
- After **5 wrong attempts** from one address, that address has to wait 15 minutes. After 30 wrong passwords from anywhere in 15 minutes, or 10 wrong two-step codes in an hour, signing in with a password pauses for everyone; browsers already signed in and the access token keep working, and a restart clears it.
- **Forgot the password?** On the server, delete `~/.optimux/auth.json` and reload the page: you can set a new one with the access token. This also turns off two-step codes and signs out every browser. To move two-step codes to a new phone, turn them off (password and a current code), then set them up again.

The token stays useful for scripts: they can call the API with the header `Authorization: Bearer <token>`. You can always find it in `~/.optimux/secrets.env` and replace it in **Dashboard → System**.

### Language

Optimux speaks **English** and **Italian**. Click the **flag** at the top right of any page (or open **Dashboard → System → Language**) and pick one. The choice is saved on the server, so every browser, and the sign-in page, uses it. It changes the pages, menus, buttons and tooltips; the instructions sent to the models stay in English (that keeps their behaviour and cost the same), and the models answer in the language you write in.

### First-time setup (5 minutes)

A new install shows a **Getting started** card in the chat with these same steps. Each step ticks itself when it's really done, and **Go →** opens the right page; **–** makes the card small, **Don't show again** hides it, and it always stays in **Dashboard → Getting started** (under Help, with **Show in the chat** to bring it back). An install that already had requests before this card existed doesn't get the pop-up, only that list. The card never calls a model. Under each step, a short line says what Optimux found (for example *2 models ready.* or *Active: notes-api.*), green when the step is done.

1. **Add your models.** Open **Dashboard → Models**, add a model (for example `gemini/gemini-3.6-flash`) and paste its API key. Click **Test**: a tiny call (a fraction of a cent) checks that the model and key work. See *Models* for details.
2. **Choose who does what.** In **Dashboard → Routing**, pick the Conductor, the Simple model and the Complex model. Each one in the list shows its price — what a million tokens in and out cost — and the line under the box repeats it for the one you picked, with the cached price and where the numbers come from (your own prices, or LiteLLM's list). A good start: a fast, cheap model for the Conductor and Simple, a strong one for Complex.
3. **Set your Workspace folder.** In **Dashboard → Scope**, set the folder that holds your projects, for example `/home/you/git`. Every folder inside it becomes a project. Optimux must be able to write in it, or the folder is refused. On a server, the service may only write inside `/var/lib/optimux`, so use a folder there that the `optimux` user owns: `sudo install -d -m 750 -o optimux -g optimux /var/lib/optimux/projects`. (Another place, such as a second disk, works after allowing it with a drop-in: `sudo systemctl edit optimux`, then `[Service]` and `ReadWritePaths=/srv/work`; a drop-in survives `optimux update`.) Changing the folder keeps your chats, costs and memory, which belong to project names; if the active project isn't in the new folder, the Workspace itself becomes active.
4. **Turn on the sandbox** (recommended): install bubblewrap (`sudo apt install bubblewrap` on Debian/Ubuntu), then tick **Dashboard → Execution → Sandbox**. Commands can then only change the project they work in. See *The sandbox*.
5. **Choose your features:** automatic **memory** updates after each chat (a small cost per chat), **plan mode** for big tasks, and **skills**. The defaults are fine to start; the card has the three switches and a **These are fine** button.
6. **Pick a project** in the drop-down next to the logo, or create one with the **+** next to it (or by asking: *"create a new python project called notes-api"*).
7. **Send your first request.**
8. **Optional but wise:** set a monthly **budget** for the project in **Dashboard → Budgets**, choose the **autonomy** level (what runs without asking) in **Dashboard → Execution**, take a first **snapshot** in **Dashboard → Backups**, connect **GitHub** in **Dashboard → GitHub**, and on a server turn on **two-step codes** in **Dashboard → System**. Optional steps never hold back *You're ready*.

You're ready. Type a request and press **Enter**.

### Your first request

Try something small to see how it works:

> *what does this project do? look at the files*

You will see, in order: which tier answered (**Routed to: …**), any commands the model wants to run (each one waits for your **Approve** at the default level, Supervised), the answer, and a line with the calls, tokens, cost and time of the reply.

## The chat screen

### The header

From left to right:

- **The dot next to the logo** shows the connection to the server: green connected, yellow connecting, red disconnected. Optimux reconnects by itself and reopens your chat.
- **A weak or lost connection** (*v0.8*): the page checks its line to Optimux every 5 seconds, so it knows within seconds, not minutes. A bar at the top says **Weak connection to Optimux** (amber: a check waited more than 3 seconds; the reply may arrive late, nothing is lost) or **No connection to Optimux for N s** (red). A request that is running is **not** stopped by this: it goes on on the server for up to 2 minutes, with everything it does kept in the chat. When the connection comes back, the page gets the request back as far as it went (**Back online**), the question it was waiting on is asked again, and the reply continues. If no page comes back within 2 minutes, the request stops and the chat says so; what it did until then is kept. This also holds when you close the tab or reload: the request stops 2 minutes later unless a page of that chat is open again. **Stop** stops it at once, as always.
- **The logo and the name** take you back to your **most recent chat**, in whichever project it is (the project menu follows), or to the **Workspace** when there is no chat yet. In the Dashboard, the logo at the top of the sidebar does the same and closes the Dashboard. Chats of archived or deleted projects are skipped.
- **The project menu** chooses the active project, or **Workspace** (no project). Switching opens that project's latest chat.
- **+** next to it creates a **new project** with a form (no model involved, so it costs nothing; see *Creating a project*).
- **The line above the chat** shows the chat's name. When you scroll down a long reply, it shows the prompt that reply answers instead (and the chat's name next to it, if you renamed the chat). **More ▾** shows the prompt in full (until then you see the first half of it, then **…**); the **↑** button on its right scrolls all the way to the top of the chat. The line sits above the chat with a little room under it, so it never covers the text. A second **↑** at the bottom right, next to the scrollbar, goes up one prompt per click: first to your last prompt, then the one before, and so on. Under every reply, below its models, cost and time, a line gives the date and time it was made, down to the second.
- **Scrolling during a reply** (*v0.8*): the chat follows the reply only while you're at the end. Scroll up to read, and it stays where you are; **↓ Working…** (or **↓ Approval waiting**) at the bottom right brings you back to the end and following again.
- **The waiting line** (*v0.8*) under a reply says what Optimux waits for before the first words: *Choosing a model*, *Scout is listing the project's files*, or *Waiting for* the model, with the seconds. After 20 s it notes that the model may be thinking before it answers. When a model call has been silent for 15 seconds, Optimux checks that its machine still reaches the provider's own address (a plain connection, nothing is sent) and adds what it found: *api.anthropic.com answers, so the model itself is slow or thinking*, or *This Optimux machine can't reach api.anthropic.com: check its internet connection*.
- **The green signal** under a reply, with a light that shows the road around it, means the request is still running: Optimux is waiting for a model, or for your approval: before the first output and between steps, while the model thinks about the next one.
- **The Plan chip**, next to *New chat* under the message box, shows the plan mode (*Plan: Off*, *Ask first* or *Automatic*; see **Plan big tasks**). Click it to switch to the next mode; it's the same setting as in Dashboard → Routing. It's dimmed when you picked a model by hand, because then nothing is planned.
- **The cost button** shows this month's cost for the active project, or *spent / budget* when it has a budget (yellow from 80%, red from 100%). It moves with every model call and counts like a mechanical counter: the last digit turns one step at a time, and the digit to its left turns when the last one passes 9. Hover it for today, this month, all time and this browser session; click it to open Budgets or the Overview.
- **The memory pill** appears briefly while project memory is being updated in the background ("Updating memory…", then "✓ Memory updated" or "Memory: nothing new").
- **History** opens the list of past chats; **Dashboard** opens the settings and reports.

A chat is named after its first message. Rename it with the **✎** next to its name above the chat (at the top of the chat, before you scroll), or in **History**.

### Writing a request

- **Enter** sends; **Shift+Enter** adds a new line. Your message shows with its lines as you wrote them.
- **Lists** (*v0.8*): start a line with `1.` or `-` and a space (the item moves in a little); **Shift+Enter** then starts the next item (`2.`, `-`). **Shift+Enter** on an empty item ends the list, and the line is plain text again. An empty last item isn't sent. Sent, the list shows indented.
- **A line between backticks**, like `` `npm test` ``, shows as a terminal line in your message, with a copy button. Backticks inside a sentence stay inline code.
- **When a reply needs you** (*v0.8*): a reply can stop and wait, for a command, a file change, a form, or a model that isn't answering. Wherever you are, the browser tab's title becomes **⚠ project · Optimux** until you answer. Inside Optimux, when the chat is covered (the Dashboard is open, or the Studio with its chat column closed), Optimux's own card drops in at the top: **Optimux · Action needed**, the project, what is waiting, and **Go to the chat**, which opens the chat at the question. It stays until you answer; **×** hides it (the tab's title keeps saying it). Nothing to turn on, and no permission. For when Optimux is not the tab in front (another tab or window), **Dashboard → Execution → When a reply needs you → Notify me on this computer** also sends a notification from the browser: the browser draws that one, so it looks like the browser's, with the Optimux logo; it names the project and what is waiting, stays until you act, and clicking it opens the chat at the question. The browser asks for permission the first time, and the choice is kept in that browser, so turn it on again on your other devices.
- **What was sent** (*v0.8*): under every reply, **What was sent** opens the prompt of each model call that reply made, exactly as it left your machine (saved keys already hidden). On the left each model that answered is listed once, with its calls under it (numbered in the order they were made: the Conductor's, then the model's, one per step). On the right is the picked call, part by part: **Optimux's instructions**, **Your memory** (the personal, professional and project notes put into the prompt), **You**, **The model, earlier**, **Tool the model asked for**, **Tool result**, and **Tools Optimux offers the model** (the definitions of the tools, which count as tokens too; Optimux adds them to every call, the models don't offer anything). A bar at the top shows how much of the prompt each kind takes; sizes are estimates (4 characters ≈ 1 token) beside the provider's own count. The memory and your last message start open; **Open all**, **Fold all** and **Copy all** do the rest. Two things this makes visible: the Conductor only picks the model (it gets its own short instructions and your request, no memory, and it never rewrites your request), and every step sends the whole conversation again. The prompts are kept in Optimux's own data for 14 days (**Dashboard → History → What was sent to the models**; 0 keeps nothing), and text that repeats from call to call is stored once. The scout's and the planner's calls are in the reply's list too, with the memory shown apart inside their first message. Every kept call is also found in **Dashboard → History**: the block **What was sent to the models** (closed until you open it) lists every request you made, newest first, one row each with a **+**; there is no chat level, each request stands on its own (the chat's name is on the right of the row). The row shows the first half of your request followed by **…**. Open it and everything that was sent for it is right there, no further clicks: first the **meta-prompt** (Optimux's instructions and your memory), then the **Conductor** call, then the **Executor** (SIMPLE or COMPLEX, each with its model) and every call it made, each with its date and time down to the second. What a call answered closes its box (**What the model answered**), read from the chat's own record; the Conductor's choice of model is not text, so it has none, and a request outside a chat has none either. A call shows only what it added; the earlier conversation it sent again is counted on a line ("Earlier in this chat: …"), and **Whole prompt** shows the call exactly as it left your machine. Every open text has a copy icon (all its text) and, when it holds JSON, Markdown or code, a **View** button that shows it formatted; **Original** brings the plain text back. The small arrow icon after a request opens its chat in the chat page, already scrolled to that request (your prompt at the top), with **← Back to History** at the top to return to the same list. The block's header shows how many requests there are, open or not. **Keep them for N days**: prompts older than that are deleted for good, a few times a day. If you choose a shorter period, Optimux first says how many requests and calls that would delete and waits for your answer: **Delete them and keep N** or **Keep the old period as before**. A part shows only the start of its text on the row; open it for the rest. Calls made outside a reply (a memory update, a commit message written by **✨ Write it**, a skill draft) are rows of their own, named for what they are, and calls made outside any chat are under **Outside a chat**. The filters at the top (project, period, active or archived, and the search) act on whichever block is open, **Chats** or **What was sent to the models**; in the second, the search also looks in the chat's name, the names of the models and the whole text of your request, including the words the row hides. Replies from before this version have no button.
- **Copy** (*v0.8*): every code block in a reply, every command the assistant ran, and the command in **Approval required** has a copy icon; it turns into a green tick for a moment. Next to it on a code block, **⤢** opens it in the code viewer. A long line scrolls under the code, never under the icons.
- Type **`/`** to see the commands and your skills. Arrow keys move, **Enter** or **Tab** picks one.
- The selector under the box says **⚡ Auto-Router** by default: the Conductor chooses the model. Pick a specific model to force it for your requests (it then stays selected until you change it back).
- **+ New chat** starts a fresh conversation. The model forgets the previous one, which also makes requests cheaper.
- While a request runs, the send button becomes a red **Stop** (or press **Esc**).

### Commands you can type

| Command | What it does |
|---|---|
| `/new` | Start a new chat (same as the New chat button). |
| `/simple` | Use the Simple tier for the rest of this chat (the Conductor stops switching). Add a request after it to send it right away: `/simple explain this error`. |
| `/complex` | Same, with the Complex tier. Useful when you know a task is hard. |
| `/plan <task>` | Split this task into steps for the cheaper model (see *Plan big tasks*), even if the Conductor wouldn't. |
| `/noplan <task>` | Do this task the usual way, without a plan. |
| `/<skill>` | Run a skill, e.g. `/run-tests` or `/run-tests only the unit tests`. |
| `/skill <name>` | Same as `/<name>`. |

### Anatomy of a reply

A reply can contain, from top to bottom:

- **Routing notes** in blue: *Routed to: gemini/gemini-3.6-flash (simple)*, *Skill: run-tests*, *Escalated to …*.
- **Thinking**, collapsed: the model's reasoning, when the provider shares it. Click **▸ Thinking** to read it, **Copy** to copy it. Some providers (Gemini) share only a summary or nothing; then you see *"Thinking: N tokens (the model didn't share the text)"* so you still know it was billed.
- **Command boxes**: the command, its **exit** code (green 0 = success, red = failure) and its output. **View** opens the command and output in a side panel with syntax highlighting, line numbers, a language picker, **Wrap** for long lines and **Copy**.
- **The answer**, in Markdown. Code blocks have a **View** button in their corner too.
- **The usage line**: which models were called and how often, tokens (with thinking), cost and time. While the reply is still running, a pulsing **So far:** line shows the cost growing after every model call. Commands themselves are free; only model calls cost money.
- **Buttons**: **Copy** (this question and answer as Markdown), **Save as skill** (turn this chat into a reusable skill; costs one model call), **Escalate ↑** (re-run your last request on the Complex model; shown after a Simple reply).

### Approving commands

Before a command runs you see **Approval Required** with the full command (unless the project's **autonomy level** lets it run; see *Autonomy levels*):

- **Approve** runs it once. **Reject** refuses it; the model is told and continues without it. It won't try the same thing again unless you ask it to later in the chat.
- **⏱ Time limit** (commands only): how long this command may run before Optimux asks whether to keep waiting. It starts at your setting (**Dashboard → Execution → Timeout**, 2 minutes by default); pick **10 min**, **30 min** or **No limit** for this one command, for example before you leave a long install running. While it runs, the command shows its running time and limit, like `⏱ 0:45 / 2:00`.
- **Why reject?** (optional): type a few words next to Reject, such as *no pipes* or *use pytest instead*, and press **Enter** or **Reject with reason**. The reason goes to the model together with the refusal, in the same step, so it can try again the way you want without waiting for its reply first. It works the same for file changes and for archiving a project. Leave it empty for a plain Reject.
- **Approve and stop asking in <project>** (commands in a Supervised project) runs it and sets the project to **Checkpointed**: from then on its file changes and ordinary commands run without asking, while pushes, deletions, installs, network use and paths outside the project still ask. Change it back in **Dashboard → Execution**. It isn't offered for a command that would ask at every level.
- When a command or change asks for a reason other than Supervised, the box says why in yellow, for example *Always asked: it publishes (git push, GitHub)*.
- A red **Outside the project** box appears when the command touches paths outside the active project. These always ask, at every level.
- Creating a project shows a **form** instead (see *Creating a project*); creating and archiving always wait for you, at every level.
- A **file change** (marked **✎ project file**) shows the file and its diff: removed lines in red, added lines in green. Nothing is written before you press **Approve**. See *Writing files*.
- **Approve all edits in this reply** (file changes only) approves this change and the next file changes of the same reply, so a reply that edits five files asks once. Their diffs are still shown in the chat. Commands still ask one by one, and the next reply asks again. File changes can never reach outside the project, so this never covers anything else. A **rewrite of a file that already exists** (the whole file written again) still asks, with a yellow note: a model that rewrites a file from scratch can drop what mattered, such as `.env` from a `.gitignore`.

### When a reply stops early

If a reply was stopped, hit a limit or failed, the last reply shows why, with buttons:

- **Continue ↻** lets the model carry on from where it stopped (after Stop, a step limit, a budget pause or a repeated action).
- **Retry ⟳** sends your original request again.
- **Raise budget** opens Budgets when the project's budget blocked the request.

### Copying and exporting

- **Copy** under a reply copies that question and answer as Markdown.
- **Copy session as Markdown** (below the last message) copies the whole chat, with commands, outputs, exit codes, thinking and costs.

### History

**History** in the header opens a drawer with your chats: this project, all projects, or archived ones, with a title search. Each chat shows its project, date, number of turns and cost, and can be **opened** (to continue it), **renamed**, **archived** or **deleted** (you type the title to confirm; its cost records are kept). **Dashboard → History** is the full-page version, with filters and sorting.

A chat whose project was **archived** or **deleted** opens **read only**: you can read it, but not continue it, because its folder is gone and commands couldn't run there. A bar above the input says why, with a button back to your current project. To continue the chat, restore the project first (**Dashboard → Projects → Archived projects**). The project selector is locked while a reply is running or waiting for your approval, so the chat on screen always belongs to the project shown.

Chats are saved as you go and **survive server restarts**. Opening a chat restores both what you see and what the model remembers of it.

## The Workspace and projects

### Two levels

Optimux works on two levels, and the project menu next to the logo switches between them:

```
/home/you/git/            ← the Workspace folder (set in Dashboard → Scope)
├── notes-api/            ← a project
├── website/              ← a project
└── .archive/             ← archived projects
    └── old-experiment/
```

- **The Workspace** is the folder that holds all your projects. Choosing **Workspace** in the menu means *no project is selected*: you are talking to Optimux about your projects as a whole.
- **A project** is one folder inside the Workspace. Choosing it in the menu means you are working *on* that project: its files, its commands, its memory.

### What changes between them

| | Workspace (no project selected) | A project |
|---|---|---|
| What you do there | Manage projects: list, create, switch, archive | Work on the code: read, edit, run, test |
| Commands start in | The Workspace folder | The project's folder |
| Commands may change (with the sandbox on) | The whole Workspace folder | Only that project's folder |
| Memory sent with requests | Personal and professional | Personal, professional **and the project's memory** |
| Automatic memory updates | None (there is no project memory) | After each finished chat |
| Project skills | Not available | `<project>/.optimux-skills/` |
| Chats, costs, budget | Counted under *Workspace* | Counted for that project |
| Project actions | List, create, switch, archive | List, create and switch |

**Rule of thumb:** select a project as soon as you work on one. You get its memory, its skills and its budget, and commands are confined to it. Use the Workspace to organize projects, not to edit code.

### Working in a project

When a project is active:

- commands start in its folder, and commands reaching outside it are flagged before you approve them;
- its **project memory** is sent with every request and kept up to date automatically;
- its chats, costs and budget are tracked separately;
- its own skills (in `<project>/.optimux-skills/`) are available.

Nothing Optimux keeps (chats, memory, costs, keys) is written inside your project folders, except project skills you create there on purpose. Your repositories stay clean.

### Creating a project

There are two ways, and both end in the same form:

- **The + button** next to the project menu (or **+ New project** in Dashboard → Projects). No model is involved, so it costs nothing.
- **Ask in the chat**, for example *"create a private Python project called scraper on GitHub"*. The model fills the form in with what you said and shows it in the chat instead of an approval box; it doesn't ask you questions one by one, so this costs one model call.

The form has:

| Field | What it does |
|---|---|
| **Name** | The folder (and GitHub repository) name: letters, digits, `.`, `_`, `-`. The path is shown under it; a name that exists already is flagged as you type. |
| **Starter files** | The kind of project. *Basic*: README and `.gitignore` only. The others also get their usual folders and a `.gitignore` for their build files: *Python* (`src/`, `tests/`), *Web page* (`css/`, `js/`, `assets/`), *Node.js* (`src/`, `tests/`), *Java* (`src/main/java/`, `src/test/java/`), *C* and *C++* (`src/`, `include/`, `tests/`), *Rust* (`src/`, `tests/`), *Go* (`cmd/`, `internal/`), *Firmware* (`src/`, `include/`, `lib/`, `test/`, `docs/`). Only folders are made, no build file and no code: that stays your choice. The kind, and the description if you wrote one, also become the **first lines of the project's memory** (two short lines, sent with every request), so the models know what they are working in from the first message. Memory that is already there for that name is never replaced; you can edit or remove the lines in **Dashboard → Memory**. |
| **Git repository** | `git init`, a commit template and a first commit. |
| **Also on GitHub** | Creates the repository with `gh` and pushes the first commit. **Private** or **Public**. Greyed out, with the reason and a *Set up GitHub* link, until GitHub is set up. |
| **Description** | Optional (up to 350 characters): goes in the README and on GitHub. Leave it empty for now if you like. |
| **Open it when it's ready** | From the **+** dialog: switches to the new project. In the chat (*Offer to open it when it's ready*): you stay where you are and can finish reading the reply; a small **Open <name>** button appears above the chat box, and the chat moves to the new project only when you click it (× dismisses it). The conversation you were in stays in History under its own project. |

Nothing is created until you press **Create project**, and the server checks every value again. A notification slides in when the project is ready (with a link to the GitHub repository); if a step failed (for example the push), the folder is kept and the notification says so. Creating a project always waits for you, at every autonomy level.

### Cloning a project from GitHub

**+ New project → From GitHub** (or **Clone from GitHub** on the Projects page) lists the repositories your GitHub sign-in can see (Dashboard → GitHub): yours, those you collaborate on, and your organizations', newest first, with search. Repositories already in your Workspace are marked *in your Workspace as …*; you can still clone them again, as a separate copy (for example to try two approaches side by side): the folder name then starts as *name-2*, *name-3*…, and the copy comes from GitHub, so changes you haven't pushed from the first copy aren't in it. A copy pushes to **its own branch**, named after its folder (see **Pushing and cloning by hand**), so it never changes the original's `main`.

Pick one, check the folder name, and press **Clone**. The clone runs on the Optimux machine in the background, with its progress shown and a **Cancel** button; it keeps going if you close the window, and a notification says when it's done. *Open it when it's ready* switches to it.

While it runs, the clone sits in a hidden `.clone-…` folder in the Workspace and only takes its name when it's complete, so a half-done clone never shows up as a project. A failed or cancelled clone leaves nothing behind, and it never touches anything else: if a folder with the same name appears in the meantime, that folder wins and the clone is discarded.

- It's a one-time import: after that, pulling and pushing are yours, as with any repository.
- The token is used only for that command (git asks `gh` for it), so it isn't written into the project's `.git/config`; the origin is the plain `https://github.com/owner/repo.git` address.
- Submodules and Git LFS files aren't downloaded, and the repository's hooks don't run. Fetch them yourself (`git submodule update --init`, `git lfs pull`) if the project needs them.
- A fine-grained token sees only the account or organization it was made for; give it access to more in GitHub if some repositories are missing.

No model is involved, so cloning costs nothing.

### Changes made outside Optimux

While Optimux is open in a browser, it notices folders added, removed or renamed in the Workspace (and in `.archive`) outside Optimux: made by hand, cloned in a terminal, or by a command. The project menu and the Projects page update by themselves within a few seconds.

### Managing projects from the chat

The model has dedicated project actions; it never uses shell commands (`mkdir`, `git init`, `gh repo create`) for these:

- **list** the projects (with git status, GitHub remote and last change);
- **create** a project, through the form above, from the Workspace or from inside another project;
- **switch** to a project (doesn't change anything on disk, so it doesn't ask);
- **archive** a project, from the Workspace: its folder moves to `<Workspace folder>/.archive/`; its chats, costs and memory are kept. Archiving always asks for your approval.
- **check the git state** of the open project (**project_status**): Optimux itself runs `git fetch`, `git status` and the last commits, with the network, and shows them in the reply like a command. It asks nothing, since it changes no file. The model is told to call it before saying anything about commits or pushes, instead of guessing or repeating an older state.
- **push** or **update** the open project (**push_project**, **update_project**): the same **Push…** and **Update…** windows as the buttons open in front of the chat, with the model's commit message filled in. Nothing is sent until you confirm there, at every autonomy level; closing the window means no, and the model is told what you did. A `git push` the model runs as a command fails anyway: commands have no network or GitHub sign-in.

Projects are **never deleted from the chat**: the model can archive, but it can't restore or delete. Those are buttons in Dashboard → Projects (see below), so a manipulated model can never destroy a project.

### GitHub

To create GitHub repositories, Optimux needs two things **on the machine it runs on**: the GitHub CLI (`gh`) and a sign-in. The installer puts `gh` on the machine whatever you answer, so later only the token is left: paste it in **Dashboard → GitHub**, or run `optimux github`. (If `gh` could not be installed, for lack of sudo or a package, the installer says so and `optimux github` tries again.)

1. Create a token at github.com → Settings → Developer settings → **Fine-grained tokens** → *Generate new token*: Repository access **All repositories**; permissions **Administration: Read and write** (creates repositories) and **Contents: Read and write** (pushes the first commit). A classic token with the `repo` scope works too.
2. Paste it in **Dashboard → GitHub** and press **Check and save**. Optimux asks GitHub whose token it is before saving it, and warns if a classic token lacks the `repo` scope. (With `optimux github` or `admin remove-github` on the command line, restart Optimux afterwards so a running server picks the change up.)

Instead of a token, Optimux also uses `gh auth login` if it was done by the user Optimux runs as (common on your own computer).

The token is kept in `secrets.env` with the other keys, and only the two steps that talk to GitHub use it (`gh repo create`, and the push, which goes over HTTPS through `gh` as git's credential helper, so the token is never written to a git config or shown on a command line). **Commands the model runs don't get it**, and with the **sandbox** on they can't read `secrets.env` either, so the model can't push or change your GitHub account. With the sandbox off, an approved command runs with Optimux's permissions and could read it (or use `gh`'s own sign-in): review commands, or turn the sandbox on. Pushing later is up to you (see **Pushing and cloning by hand** below).

**Who commits.** The first commit (and commits the model makes, when you approve them) use git's own name and email. Set a different **name and email** in Dashboard → GitHub (saved on their own, with their own **Save**). On a server the Optimux user usually has none, so saving a token fills them in with your GitHub account and its private `…@users.noreply.github.com` address when git has nothing set.

### Push and Update from GitHub

On each project's card in **Dashboard → Projects**, **Push…** and **Update…** do the git work for you, after you check it. Under a reply that changed files, the *Files changed* box has a **Push…** link too, and the model can open the same windows when you ask it to push (see *Managing projects from the chat*). Either way only your click pushes.

**Push…** opens a window that shows, before anything changes: the branch and repository it pushes to (a copy uses its own branch, see below), every file it will commit with its +/− counts (a deleted or halved file in red), and a box for the commit message. **✨ Write it** asks the Simple model to write the message (its cost is counted in the header like any other call): it reads the project's commit template if there is one (`commit-template.txt`, `.gitmessage`, or git's `commit.template` inside the project), the last few commit titles and the changes, and fills the box. It's one small paid call, shown with its cost, and you can edit the result. **Commit and push** then commits everything shown (`git add -A`) and pushes. It stops, with the reason, when:

- **GitHub has commits this project doesn't** ("Update first"). Optimux never forces a push.
- **A file contains one of your saved keys** (an API key, the GitHub token): the file and the key's name are shown, never the key. Such a file is never sent to a model to write the message either.
- Git has **no name and email** to commit with (Dashboard → GitHub).
- A **request is running** in the project, or the files changed after the window opened (open it again).

Files named like secrets (`.env`, `*.pem`) and files over 50 MB are warnings: you tick "I checked the warnings" to go on. So is a **changed origin**: Optimux remembers where each project last pushed from Optimux, and if `origin` points somewhere else now (a command can run `git remote set-url`), the window shows the old and the new address before anything is sent there.

**Update…** fetches from GitHub and shows the new commits (title, author) and the files they change. **Update** then moves the project to them, **fast-forward only**: if you changed a file the update also changes, or this project has commits GitHub doesn't (the histories went apart), it stops and tells you what to do. It never merges, resets or stashes your work. A copy updates from its own branch.

Both use the saved GitHub token for that one call only (never in a URL or a git config), and git hooks don't run.

### Pushing and cloning by hand

The model can commit (when you approve the command) but **can't push**: its commands don't get the GitHub token, and on a server the sandbox has no network either. A push it tries fails with *Could not resolve host* (Optimux then adds a line explaining that the sandbox has no network) or asks for a username. Use **Push** on the project, or push from a terminal on the machine Optimux runs on.

**The quick way:** on the project's card in **Dashboard → Projects**, press **Push manually** or **Pull manually** and **Copy** the one-line command it shows. It's made for that project: its folder, its GitHub address, the user Optimux runs as (through `sudo` on a server) and the saved token for that one command. *Push manually* commits every change first as *Update from Optimux* (edit the message before running it if you like), with the name and email from **Dashboard → GitHub** (on a server, git itself usually has none), then pushes the current branch. *Pull manually* is for another computer: run it in the folder where you keep your projects; it clones the project the first time and pulls after that. Pick **SSH** to clone with your SSH key, and put your SSH host alias (from `~/.ssh/config`) in the *host* box if you use one; the browser remembers it. The address never contains a token, even if the project's origin does. **A copy** (a project whose folder isn't named like its repository, such as `t3-off` cloned from `makerhub2`) pushes to a branch named after its folder (`HEAD:t3-off`), because the original and every other copy share the same repository: pushing them all to `main` would replace each other's work, and git would refuse the second push. Its *Pull manually* clones that branch into a folder with the copy's name. To push a copy to `main` on purpose, change `HEAD:t3-off` to `HEAD` at the end of the command. The sections below explain the same commands step by step.

**On your own computer**, where Optimux runs as you and `gh auth login` is usually done, a plain push works:

```bash
cd ~/git/myproject          # the project folder (Dashboard → Projects shows the path)
git status                  # anything not committed yet?
git add -A && git commit -m "Describe the change"
git push origin HEAD
```

If git asks for a username, use the token Optimux keeps, for this one command only:

```bash
set -a; . ~/.optimux/secrets.env; set +a
GH_TOKEN=$OPTIMUX_GITHUB_TOKEN git -c credential.helper= \
  -c 'credential.helper=!gh auth git-credential' push origin HEAD
```

**On a server**, the project belongs to the `optimux` user and its data is in `/var/lib/optimux/.optimux`. Run git as that user, with the token for this one command:

```bash
P=/var/lib/optimux/workspace/myproject
S=/var/lib/optimux/.optimux/secrets.env
sudo -u optimux git -C $P status
sudo -u optimux git -C $P add -A
sudo -u optimux git -C $P commit -m "Describe the change"
sudo -u optimux bash -c "set -a; . $S; set +a; GH_TOKEN=\$OPTIMUX_GITHUB_TOKEN \
  git -C $P -c credential.helper= -c 'credential.helper=!gh auth git-credential' push origin HEAD"
```

- Don't type the token at git's *Username* prompt and don't save it with `git config credential.helper store`: a stored login would let every command the model runs push too. Press Ctrl+C at the prompt instead.
- `gh` must be installed for all users (`gh --version` as the optimux user), and the token needs **Contents: Read and write** on the repository.
- If `secrets.env` isn't there, find it with `sudo find /var/lib /opt /home -name secrets.env -path '*optimux*'`.
- A project without a GitHub repository has no `origin` (`git remote -v` prints nothing). Create the repository on GitHub, then `git remote add origin https://github.com/<owner>/<name>.git` and push as above.

**Cloning it on another computer.** Once it's on GitHub, clone it where you want to work or look at it:

```bash
git clone https://github.com/<owner>/<name>.git                # public, or private after gh auth login
git clone git@github.com:<owner>/<name>.git                    # with an SSH key added to GitHub
```

A private repository needs a sign-in on that computer: `gh auth login` (then the HTTPS address works), or an SSH key: `ssh-keygen -t ed25519`, add `~/.ssh/id_ed25519.pub` in github.com → Settings → **SSH and GPG keys**, and test with `ssh -T git@github.com`. With several GitHub accounts, give each key a host alias in `~/.ssh/config` and use it in the address:

```
Host github-work
    HostName github.com
    User git
    IdentityFile ~/.ssh/id_ed25519_work
    IdentitiesOnly yes
```

```bash
git clone git@github-work:<owner>/<name>.git
```

Later changes come over with `git pull` in that folder. To bring a repository **into** Optimux, use **Clone from GitHub** (above) instead: it needs no terminal.

### Dashboard → Projects

One card per project, the whole width of the page (*v0.8*): its name with **Make active** beside it (or the *active* mark and **↗**, which opens the chat), this month's and all-time cost and the number of chats on the right, its folder with a copy symbol, the **budget** (the monthly limit, Block or Warn, how much is used, and **Change**; or **Set one**) and the last activity. The buttons are in groups: **Project** (Settings, Chats, Memory), **Cost** (Budget), **Git** (Push…, Update…, Push manually, Pull manually) and **Manage** (Archive, refused while a request runs in that project, in any tab; every open page leaves an archived project). **Where its files are** lists every place on disk that holds something of the project, each with a copy symbol: its folder, its memory file, and, when they exist, the database with its chats, costs and history, the budget and settings files, archived copies and snapshots that include it. Files marked *shared with other projects* also hold other projects' data, so deleting them isn't the way to remove one project. The name, or **Settings**, opens the project's own page (below). Cards are marked *archived*, *deleted* (folder gone, records kept) or *folder missing* (the folder disappeared outside Optimux; its history is kept). **+ New project** opens the New project form.

The page starts with the **Workspace folder**'s full path (with a copy button and a link to Scope); hovering the project menu in the header shows the active project's path too, and System → Files lists it.

**Archived projects**, under the cards, lists the folders in `<Workspace folder>/.archive/` (a hidden folder: `ls -a` shows it), each named `<project>-<date>-<time>`; the list shows the real path, and archiving tells you where the folder went:

- **Restore** moves the folder back into the Workspace (refused if a project with that name exists).
- **Delete permanently…** removes the folder from disk. Only archived projects can be deleted, so deleting always takes two deliberate steps. The dialog:
  - asks you to type **`yes I want to delete <name>`** (pasting is blocked; the words in any case, the name exactly);
  - offers two choices, each saying what goes and what stays:
    - **Delete only the folder** (the default): the folder and the project's budget go; its chats, project memory, the cost and speed of every model call, your 👍 / 👎 and the model errors stay, marked as deleted, so History, Usage, Performance and every model's statistics are unchanged;
    - **Delete the folder and everything recorded about it**: also deletes, for good, its chats, its model calls (with their cost, so the totals and the models' statistics go down), its requests with your 👍 / 👎, its model errors and escalations, its plans and its project memory with its history. The dialog shows how many of each;
  - never touches the **GitHub repository**. For a GitHub project it first asks GitHub whether the repository still exists (one request, no model): if it does, it links to its settings page, where you can delete it yourself; if it's gone, it says so. Without a GitHub sign-in (Dashboard → GitHub), GitHub hides private repositories, so the dialog can only say "deleted, or private" and links to GitHub to check.

A deleted project whose records you kept still appears in **History** and **Recent chats** with a red **deleted** mark. In **Usage** (By project, Memory updates), **Budgets** and **Projects**, deleted projects are gathered in one closed line, *Deleted projects (N)*, carrying their combined numbers so the tables still add up; click it to list them (the choice is remembered in this browser). Its budget is removed, since nothing can spend there any more.

An **archived** project's budget is **paused**: kept, so restoring the project brings it back, but listed apart under *Archived projects (N)* in Budgets and left out of the Overview, since nothing can spend in an archived project. Archived projects appear only in the Archived projects list on the Projects page, not as cards. Creating a new project with the same name makes those records belong to the new project. *Delete the folder and everything recorded about it* removes all of the records listed above, so the Usage and Performance totals go down; it's refused while another folder (archived or in the Workspace) has the same name, since they share these records.

Archiving changes no records: an archived project's chats, costs, requests, ratings and model statistics stay and keep counting in Usage and Performance, and Restore brings the project back as it was.

### Dashboard → Project

*New in v0.8.* Every setting of one project on one page. Open it from a project card (its name or **Settings**), or from **Project** in the menu, which starts on the active project; the picker at the top switches to another project. It holds:

- **Autonomy**: the project's level (see *Autonomy levels*).
- **Budget**: the monthly limit, Block or Warn at 100%, and what was spent this month.
- **Models** (*v0.8*): the project's own **Conductor** (or Off), **Simple** and **Complex** models, instead of the ones in **Routing**: a cheaper Simple model for a small site, a stronger Complex model for a hard codebase. Everything in the project follows them: chat requests, escalations, fallbacks when a model fails, plans and their steps, the scout, memory updates and commit messages. A model removed from **Models** later is ignored (Routing's applies) and the page says so. **Dashboard → Routing** lists the projects with their own models.
- **Planning**: **Plan big tasks** and **Scout before Complex** for this project.
- **Memory**: the project memory itself (edit and Save; **History and undo** opens the Memory page on it), whether it is updated automatically and after how many idle minutes, and **Update now from the latest chat**.
- **Execution**: the steps per turn (Simple and Complex), the command timeout, and the network for commands (with the sandbox on).
- **Skills**: the project's own skills (shown while it is the active project, since they live in its folder).
- **GitHub and folder**: **Status**, **Identity**, Push…, Update…, its chats, and Archive. Hover a button to see what it does.
  - **Status** (*v0.8*) opens a terminal-like window with `git fetch`, `git status` and the last 5 commits, coloured like git (green: ready to commit; red: changed or new, not added yet), and a last line with how many commits there are to push and to pull. The fetch only updates what Optimux knows about GitHub; your files and commits don't change. **Refresh** runs it again, **Copy** copies the text. Saved keys in the output are hidden.
  - **Identity** (*v0.8*) shows, in the same window, who talks to the remote: the name and email your commits get (`git var GIT_AUTHOR_IDENT`), the remote (`origin`), and the account the remote sees. For an SSH remote it runs `ssh -T` to it, as the user Optimux runs as (on a server, the service user, with its own keys); GitHub answers *Hi* and the account name. It never asks anything: an unknown host key fails (*Host key verification failed*) instead of being added, so connect once with `ssh -T git@github.com` as that user and check the key. For an HTTPS GitHub remote it shows the account of the GitHub token saved in Optimux (`gh auth status`), the one Push and Update use. A note says when the repository sets its own `core.sshCommand`, which this check doesn't use.

A setting left on **Follow global (…)** (or a number left empty, its placeholder showing the global value) uses the value set for all projects in Routing, Memory or Execution; changing that one still changes this project. Pick a value to give the project its own; choose **Follow global** again to drop it. The project's own values apply to everything that works in the project: its chats, plans, the scout, commands and memory updates. The **Plan** chip next to *New chat* shows the active project's plan mode and, when the project has its own, changes that one. The pages in the menu keep the view across all projects. The values are kept in `config/project_settings.json`.

### The Studio

*New in v0.8.* **Studio**, next to Dashboard in the top bar, opens the active project's files on a page of their own (the address ends in `#/studio`; **← Back to chat** or the logo closes it):

- **The file tree** on the left: folders first, then files. Click a folder to open it. A letter shows what git sees: **M** changed, **U** new (not added to git), **A** added, **D** deleted, **C** a conflict; a **•** on a folder means something inside it changed. Files git ignores are grey. `.git` is never listed, and a link that leads out of the project can't be opened.
- **The editor** in the middle (*v0.8*: the first time you open the Studio it already shows the page the preview shows, so it is never an empty box): highlighting for HTML, CSS, JavaScript and TypeScript (JSX too), JSON, Markdown, Python, YAML, XML/SVG, SQL, shell, TOML, INI and Dockerfiles, and (*v0.8*) C and C++ (also `.h` and Arduino's `.ino`), Java, Rust, Go, PHP, assembly (`.s`, `.S`, `.asm`), C#, Kotlin, Scala, Objective-C, Dart, Swift, Ruby, Lua, Perl, R, PowerShell, Haskell, Verilog and SystemVerilog, VHDL, CMake, Protocol Buffers and diff/patch files; line numbers, folding, search (**Ctrl+F**), undo. **Save** (or **Ctrl+S**, **⌘S** on a Mac) writes the file in one step. A dot shows unsaved changes. If the file changed on disk since you opened it (a model edited it, for example), nothing is written: **Reload from disk** opens the new version (your changes are dropped; **Ctrl+Z** brings them back). Text files up to 1 MB open; binary files don't. Saved keys show as `••••(NAME)` (🔒 *key hidden*): keep the mark and the key is written back when you save; you can't add a key here.
- **The preview** on the right shows the result: the project's `index.html` (or the one in `dist/`, `build/`, `public/`, `out/`, `site/` or `docs/`), then each page, Markdown file or image you open while **Follow** is ticked. **⌂** goes back to the first page, **↻** reloads, **↗** opens it in a new tab. Saving reloads it. Markdown shows what you type, before you save.
- **Files**, **Editor**, **Preview** and **Chat** at the top show or hide each part (Editor or Preview always stays); **↻ Refresh** reads the files again (after a model changed them); **Dashboard** opens the Dashboard.
- **Follow a name** (*v0.8*): hold **Ctrl** (**⌘** on a Mac) and move over the code: what can be followed turns bold and underlined; **Ctrl+click** opens where it's defined, selected. In HTML: a **class** or an **id** (also in `for=`) opens its CSS rule, a local file in **href** or **src** opens that file, a function in **onclick** (and the other `on…` attributes) opens its definition; in scripts, any name opens its definition (`function name(`, `const name =`, `class Name`, a method). The file's own stylesheets and scripts are searched first (for a page: its `<link>`, `<style>` and `<script>`), then the project's (`.css`, `.scss`, `.less`; `.js`, `.ts`, `.jsx`, `.vue`, `.py`…); with more than one, a list shows them. It reads the files as saved: after unsaved edits, lines may be off. Ctrl+click elsewhere still adds a cursor, as before.
- **Find a file** (*v0.8*): type in the box above the list; files and folders whose path has every word you typed show instead of the tree, names that start with it first. **Enter** opens the first, **Esc** clears. Files git ignores and hidden ones (`.github`, `.venv`) aren't searched.
- **Resize** any part: drag the line between two parts (also the chat column's edge). With the keyboard, Tab to a line and use **←** **→**; a double-click (or **Home**) puts it back. The sizes are kept in this browser.
- **Managing files** (*v0.8*): the buttons above the file list make a new file or folder in the project's top folder, and **expand** or **collapse** every folder (Expand all leaves out folders git ignores, like `node_modules`, and hidden ones like `.venv`). Right-click a file or folder for **Open**, **Show in the preview**, **Mention in chat**, **New file…** and **New folder…** (inside that folder), **Rename…** (or **F2**), **Delete…** (or **Delete**), **Copy path** and **Copy relative path**; right-click the empty space under the list for the project's own menu. A name box opens in the list: **Enter** saves, **Esc** cancels. A name with folders (`docs/intro.md`) makes them; a rename can move a file to another folder. Renaming doesn't change other files that mention the old path.
- **Git** (*v0.8*), under the file list: every change not yet committed, yours or the model's, from any reply (the *Files changed* box under a reply lists only that reply's). Each file shows like there (**+3 −1**, *new, 12 lines*, *deleted*); click one to open it. The header shows the branch and **↑** commits GitHub doesn't have yet, **↓** commits on GitHub you don't have, as of the last Push, Update or Status (the pane never contacts GitHub itself, so it's instant and free; **↻** reads the files again). Write a message (or **✨ Write it**: a cheap model call, its cost shown) and **Commit** commits here only. **Push…** and **Update…** open the same windows as on the Project page. The same checks as Push apply: a saved key in a file blocks the commit; a secret-looking file or a big file needs *I checked*. The **⌄** at the right of the Git header folds the pane; **Push…** and **Update…** are the buttons at its bottom right (with a GitHub remote). It **updates by itself** while the Studio is open: every few seconds Optimux checks git status (on this machine, no network), and when something changed (the assistant, you, or a program outside Optimux) the file list and the pane reload; new and deleted files show in the tree too. Drag the **line above the pane** to make it taller or shorter (or focus it and use **↑ ↓**); a double click gives it back its natural height. The height is remembered in this browser.
  - **Click a file's name** to open it in the editor. The editor column is shown if you had hidden it, the file list unfolds down to the file, and its row in the pane turns blue. A deleted file has nothing to open, and the top bar says so.
  - **Diff** (*v0.8*): the **Diff** button, beside Commit, opens one scrolling window with every changed line of every uncommitted file. Each file has a bar with its name, *new* / *changed* / *deleted* and its +added −removed count; under it the lines, green for added and red for removed, with a few unchanged lines around them and a blue line saying where in the file (`@@ -1,3 +1,4 @@`). The buttons at the top jump to a file, ▾ folds one, **Open** opens it in the editor. With files added, **Only added** shows just what the next commit takes. Saved keys are hidden, a binary file says so, and a very long diff is cut after 600 lines of a file (the count is still whole). Nothing is changed by looking.
  - **Add files one by one** (*v0.8*): every file has a **+** in front. Click it and the file is *added* to the next commit (the box turns green with a ✓; this is `git add`); click again to take it back. The file itself is never touched. With files added, the line above the list says *2 of 5 added: Commit takes only these*, the button becomes **Commit 2 added**, **✨ Write it** writes the message for those files only, and the checks (a saved key in a file, a file of secrets) look at those files only. With nothing added, **Commit all** takes every file, as before. **Add all** and **Take all back** do it for the whole list. A **↻** beside a file means it changed again after you added it: the commit would take the earlier version, so take it back and add it again. Files you add in a terminal show as added here too. **Push…** then sends the commits you made: when commits are waiting and some files are still uncommitted, the Push window asks which you want. **Push the N commits already made** (where the pane's Push… starts) sends them and leaves the other files as they are, not committed; **Commit the files below too, then push** makes one more commit with every file listed, as Push always did. The button says what it will do: **Push 2 commits**, or **Commit and push**. Problems with the uncommitted files (a saved key in one, a file of secrets) only count when you choose to commit them.
- **A reminder of uncommitted files** (*v0.8*): when you come back to a project (open Optimux, switch project, open a chat) or start a new chat, and the project has files that are not committed, a card above the chat box lists them (the first 8) with two buttons. **Commit now** opens the Studio with the Git pane and the cursor in the message box: pick files, write the message or let a model write it, commit, push. **I know** closes the card and you go on as usual; it is remembered for exactly this state of the files, in this browser session, so the card returns only when the files change (or in a new browser session). The card hides while a reply is working. A project without git has no card.
- **Delete moves aside, never deletes for good**: to the desktop **Trash** (restore it from your file manager; on a server, the service user's Trash in `/var/lib/optimux/.local/share/Trash`), or, when the project is on another disk, to the Workspace's `.trash` folder. The question says what goes (files, size) and whether git tracks it.

The preview shows the project's files as they are (static files): a project that needs a build shows its built output folder, if it has one, or use **Dev server** (below). Pages that load files with absolute paths (`/assets/app.js`) don't find them; relative paths (`assets/app.js`) work.

**How the preview is kept apart.** It runs in a sandbox with its own, empty origin: its scripts can run, but they can't read the Optimux page, your sign-in cookie or anything Optimux keeps, and their requests to Optimux carry no sign-in. It is served at a private address that only a signed-in page gets (it changes when Optimux restarts). It never serves `.git`, Optimux's own data, links out of the project, or files that hold secrets (`.env`, `*.pem`, `*.key`, SSH keys), and saved keys in the files it serves are hidden. It may load fonts, styles and scripts from the web, as pages often do.

In that sandbox a page's `localStorage`, `sessionStorage` and cookies would fail, and many pages use them first thing (to remember the theme, say); the error stopped the rest of their script, so content that appears on scroll stayed hidden. Optimux gives previewed pages working ones that live in memory: they work while the page is open and start empty on every reload. (*v0.8*)

The preview also gets the Studio's slim scrollbars, unless the page styles its own. Opened in its own tab (**↗**), a page has the browser's scrollbars, as on your site.

#### A running dev server

For a project with a dev server (`npm run dev`, Vite, Next.js, Flask, Django…), switch the preview from **Files** to **Dev server** and type its port (`5173`, or with a path: `3000/admin`; `127.0.0.1:8000` works too). The preview opens **http://localhost:port** directly, so hot reload, absolute paths and everything else work as in your browser. The choice is kept per project in this browser.

- Start the server yourself, in a terminal on the machine Optimux runs on, in the project's folder (on a server: over SSH, inside `tmux` or `screen` so it keeps running when you log out). Not through the model: its commands run in a sandbox that stops everything they started when the command ends.
- Everything runs where Optimux runs: the dev server, its backend, its database and the project's files are on that machine (your server, if Optimux is on one), and the model's and the Studio's edits show at once (hot reload). Your browser only shows the pages.
- If the page calls a second port from the browser (a separate API on `8000`, say), forward that port too (`-L 8000:localhost:8000`), or let the dev server pass API calls on (Vite's `server.proxy`). A database the backend uses needs no tunnel: the backend reaches it on the server.
- **Optimux on a server**: `localhost` is then your own computer, so forward the port first, in a terminal on your computer: `ssh -L 5173:localhost:5173 you@your-server` (the **?** next to the port shows the command for yours). Optimux doesn't proxy dev servers: nothing new is exposed on the server.
- A dev server page runs at its own address (`http://localhost:5173`), not Optimux's, so it keeps its own storage and cookies, and the right-click menu and **Send to chat** work only for **Files**.

#### Send code or a part of the page to the chat

**Chat** in the Studio's top bar opens the chat as a column on the right, so you can work on the files and talk to the models side by side. Its bar shows the same cost counter as the chat's header (this month's spending, against the budget if the project has one), updated after every reply. Right-click to pick what the model should look at; it waits above the prompt box as a chip until you send, and the chat opens by itself with the cursor in the prompt box.

- **In the editor**, right-click: **Send selection to chat** (or **Send line N to chat** with nothing selected), **Mention this file in chat** (only its path: the model reads the file if it needs to), **Copy**, **Select all**, **Copy path**.
- **In the preview**, right-click: **Select this** (the element under the pointer), **Open the HTML**, **Open the CSS** and **Open the script** (the element's code opens in the editor, selected, with the file's folders opened in the list; see below), **Select an element…** (move over the page, the element under the pointer is outlined with its name and size; click to pick it: a title, a text, an image, a block), **Select an area…** (drag a box over the page), **Reload the preview**, **Open in a new tab**. The **⌖** and **⬚** buttons in the preview's bar do the same. A picked element or area stays outlined with a **↗ Send to chat** badge beside it; **✕** or **Esc** cancels. **Shift + right-click** shows the browser's own menu.
- **What the model gets**, after your prompt, as text: for code, the file, the lines and the code; for an element, the page, its CSS path (like `section.hero > p.lead`), size and position, its text, its main computed styles (font, colours, spacing) and its HTML; for an area, its size and position and the elements fully inside it (up to 25, with their text and HTML), or the element it lies in. Nothing is sent before you press Send, and **✕** on a chip removes it. Up to 10 chips at a time.
- **Open the HTML** looks for the element in the page's own HTML first: by its id, classes, other attributes (`src`, `href`, `alt`…), its text and its place among the same tags, and selects the whole element, from its start tag to its end tag. Content made by a script isn't in the HTML: then Optimux looks for its text (or its id or a class name) in the project's files (`.js`, `.jsx`, `.ts`, `.vue`, templates…) and says so. It can pick a wrong one when the page has many look-alike elements made by a script; nothing changes in your files either way.
- **Open the CSS** lists the rules of the page's own stylesheets (its `<link rel="stylesheet">` files in the project and its `<style>` blocks, also inside `@media` and `@supports`) that apply to the element, in the page's order (at equal specificity the later one wins), with the file and line; one rule opens at once. Rules for a state or a part, like `:hover` or `::before`, are listed and marked *state*. Not listed: inherited styles (a colour set on a parent), CSS from other sites, CSS a script adds (Tailwind's CDN, CSS-in-JS), and `@import`ed files.
- **Open the script** lists the lines of the page's scripts (its `<script>` blocks and its script files in the project) that name the element: its id (first), a class or a `data-` attribute. When none do, the project's other script files (`.js`, `.ts`, `.jsx`, `.vue`…) are searched, and the list says so. It's a search, not a debugger: code that finds the element another way (by its tag, its position) isn't found, and a common class name can bring lines about other elements.
- **Pictures aren't sent**: an area is described by what's in it, so every model can use it and it costs only the text.
- **After each reply** the Studio reads the files again: the tree, the open file (unless you changed it) and the preview show what the model did.

## How routing works

### The two tiers

| | Simple | Complex |
|---|---|---|
| Used for | Questions, explanations, single commands, small edits | Multi-step work, changes across files, refactoring, design, investigation |
| Typical model | Fast and cheap (e.g. Gemini Flash) | Strong and pricier (e.g. Claude Sonnet) |
| Step limit (default) | 8 model calls per request | 25 model calls per request |
| At the step limit | **No steps left** asks what to do | **No steps left** asks what to do |

Both tiers have the same tools: they can run commands, edit files and save memory.

### The Conductor

For every new message, the Conductor (one short, cheap call) classifies the request as simple or complex, and, if you have **Auto** skills, may pick one. It reads only your message, not your memory or the chat, so it stays cheap.

- It can move a chat **up** to Complex at any time.
- It moves a chat back **down** to Simple only after the previous task finished normally, so an unfinished task is never handed to a weaker model halfway.
- **Conductor: Off** (in Routing) skips this call entirely: chats start on Simple and only escalation changes the tier. Cheapest, but hard tasks start on the weaker model.
- **When the Conductor can't decide** (its call fails, it is in a cooldown, or its answer isn't the JSON it was asked for), the request starts on Simple and the chat says so: *The Conductor (…) couldn't decide: … This request starts on the simple tier. Check the Conductor in Dashboard → Models.* If you see this on every message, the Conductor model doesn't work with these settings: test it in **Models**, or pick another one.
- To keep it cheap, Optimux asks a **Gemini** Conductor for *minimal* thinking. Models that refuse an extra setting like this (Gemma, for example, served through the Gemini API) are asked again once without it.

### Escalation and fallback

- **Escalation (Simple → Complex)** happens automatically when the Simple model reaches its step limit or keeps repeating the same action. The Complex model receives the whole conversation so far and continues. You can also click **Escalate ↑** yourself.
- **Fallback** handles provider trouble: if a model fails (outage, quota), Optimux retries once, then switches to the other tier for that request. A model that keeps failing goes into a **cooldown** and is skipped until it recovers (see *Models*).
  - *From Simple to Complex, it asks first* (*v0.8*), at every autonomy level, because Complex costs more: **A model isn't answering** shows the model, why (credit or quota used up, provider busy, model retired or key wrong) and a link to **Models**. **Use … for this request** continues on Complex (a plan asks once, not for every step); **Stop** ends the request and says what to check. The next request asks again while the Simple model is still down.
  - *From Complex to Simple* (the cheaper way) it switches without asking; the chat says so.
- **No steps left** (*v0.8*): when a request uses every step it was allowed, Optimux stops and asks, whichever tier it was on. **More steps with …** gives the same model that many steps more and carries on in the same reply (ask as often as you like); **Continue on …** hands the request to the Complex model, when there is one; **Stop here** ends the reply, which keeps its work and offers **Continue ↻**. **Change the limit for every request** opens Dashboard → Execution, where **Steps per turn** sets the limit for each tier. The same **Dashboard → Budgets → Ask before a stuck request moves to Complex** turns this question off: the request then escalates or pauses by itself, as before.
- **A stuck Simple model asks too** (*v0.8*): when it reaches its step limit or repeats the same call, **The Simple model is stuck** asks before the request continues on Complex. **Stop** keeps the work so far on Simple: send a new message to go on, or press **Escalate ↑**. In a plan, a no pauses the plan at that step. **Dashboard → Budgets → Ask before a stuck request moves to Complex** turns this question off (the request then moves by itself, as before); useful for long unattended runs.

### Scout before Complex

*New in v0.8.* In an agent loop, every step re-reads the whole conversation so far, so a strong model that spends its first steps listing and reading files pays its own price for each of them. With the scout on (**Dashboard → Routing → Scout before Complex**, on by default), a new task the Conductor sends to Complex is first looked over by the Simple model:

- It may only list, read and search the project's files: no commands, nothing to approve, at most 8 lookups. It reads in Optimux itself, with the same limits as the file tools (inside the project, never `.git`, never Optimux's own data).
- It writes a short brief: the relevant files, the key lines, what exists and what is missing. It doesn't do the task.
- Optimux adds the project's file list and every lookup with its real result, and tells the Complex model to rely on them instead of searching again. When what the task works on doesn't exist, the Complex model says so and asks you how to go on.

The brief is folded under *Scout brief* in the chat. The reply's cost line shows the scout's share (*scout $…*, with the details on hover), and Usage and Performance list it as **scout**. In the savings view the scout's calls are compared with the Complex model's prices, because with everything on Complex the Complex model would have done this reading itself.

It runs only when the Conductor itself chose Complex: never with the Conductor *Off*, after `/complex`, with a model picked by hand, or for an escalation. It is skipped, and the chat says why, when the request already names its files, when the chat was already on Complex, with no project or an empty one, and when Simple and Complex are the same model or the Simple model is unavailable. It adds a few seconds before the Complex model starts. A passing error (Gemini's *503 overloaded*) is tried twice more, after 2 and 5 seconds; if the scout still fails, or takes longer than 150 seconds, the Complex model starts without a brief.

### Pinning and overrides

- `/simple` or `/complex` **pins** the tier for the rest of the chat; the Conductor stops switching. **New chat** unpins.
- Choosing a specific model in the selector under the chat box **overrides** routing for your requests: that model answers, with the Complex step limit, and no automatic switching.

### Steps and turns

A **turn** is one request and its reply. A **step** is one model call inside it: the model calls a command, reads the output, decides the next command, and so on. Each step resends the conversation, so long turns cost more per step. Step limits (in **Dashboard → Execution**) cap how far one request can go before Optimux escalates or asks you.

### Plan big tasks

*New in v0.4, off by default.* We measured it on six everyday tasks (a landing page, a small API, a theme switch, a small fix, a command-line tool with tests, CI setup), each done once with plans and once without. Plans never gave a better result, and cost about 18% more in total. (One run per task and mode; its raw records weren't kept, so treat it as an observation, not a reproducible result: see [docs/evaluations](https://github.com/optiware-ai/optimux/blob/main/docs/evaluations/README.md).) Splitting closely connected work between models lost details (tests written by one model didn't match the code written by another), and a step whose tool couldn't run stopped the whole plan. So the Conductor doesn't offer plans unless you turn it on. Try `/plan` for a large task with clearly separate, routine parts.

A big task usually mixes hard thinking with routine work: reading files, writing code to a clear spec, running tests. Without a plan, the Complex model pays for all of it. With **Plan big tasks** (in **Dashboard → Routing**), the Complex model first writes a short plan of 2 to 8 steps, and each step runs on the tier it needs: routine steps on Simple, only the hard ones on Complex.

- **Off** (the default): never plan. `/plan <task>` still plans one task.
- **Ask first**: show each plan and wait until you press **Run** (or **Cancel**).
- **Automatic**: show each plan and start it at once; you can still stop it.

The Conductor decides which tasks are worth a plan: a request to do work now, in separate phases, with routine parts. Nothing is planned for creating, switching or archiving a project (Optimux has its own tools for that), or for a request too vague to act on without asking you first; the planner itself can also decline ("Not planned: …"). Nothing is planned either when you picked a model by hand, when a skill runs, when no project is active, or when Simple and Complex are the same model or one of them is unavailable. `/plan <task>` plans anyway (it says why when it can't), and `/noplan <task>` never plans.

Planning costs one Complex call (two if its first answer can't be used); it is shown in Usage with the role **planner**. The planner gets your request, the project memory and the list of the project's files (up to 300 paths). It doesn't open files or run anything. If it can't make a usable plan, the task is done the usual way, and the chat says so. A new request replaces a plan that hasn't started.

The chat shows the whole plan as a card: for each step, what it will do (**Do**), how it knows it is finished (**Done when**) and the files it creates or changes (a step isn't accepted until they exist), then the final **Check**. Read the steps before you run them: a cheap model will work from these instructions alone. When the planner model shares its thinking (Claude does; Gemini keeps it hidden), you can open it above the plan. For risky changes, take a Workspace snapshot first (**Dashboard → Backups**).

Before you run it, the card shows:

- **An estimate**: a cost range for the steps (and the check), from the average cost of your recent calls on each tier: 2 to 4 calls for a Simple step, 1 to 3 for a Complex step and for the check. Steps start from a small context, so the real cost is usually lower. With no priced call on a tier yet, it says so instead of guessing. A paused plan shows the estimate for what is left.
- **The planning cost**: what the planner's call cost.
- **Edit**: change a step's tier (**Make it simple** / **Make it complex**) or **Remove** a step. Each change is saved at once. A plan keeps at least 2 steps and one Simple step; for anything else, **Cancel** and ask again. A removed step's number is used by the next step, but later steps that mention it keep their text, so read them again.

**How a plan runs.** The steps run one after another, each on its own tier and in a **fresh, small context**: the usual instructions, the goal, the step itself, and what the earlier steps handed over, never their whole conversation. That is where the savings come from.

- A step ends by reporting a short **result** (what it did, the files it changed) for the next steps. A step that decides something longer the next steps must follow, such as a design or a list of test cases, also leaves **notes**; the card shows them under the step. Results and notes are kept in Optimux's database (in `~/.optimux`), never in your project.
- Commands follow the project's autonomy level as usual (at Supervised, the default, each one waits for your approval) and run in the sandbox when it is on; the budget is checked before every model call.
- The card updates live: each step's status, model, number of calls and cost, and the plan's cost so far. In the reply below it, each step has a heading with what it did (commands, output, text) under it; a finished step folds, and a click opens it again.
- At the end, the plan's **check** runs as a last Simple step (for example, running the tests) and writes the reply. It ends with a verdict shown on the card: **✓ Passed**, **✗ Failed** (the card's status says *done · check failed*), or **? Not verified** (*done · not verified*) when the check couldn't run, for example because a tool or package is missing, or when the model gave no verdict. Steps are done either way; the verdict tells you whether to trust them. A plan without a check gets a summary of the step results, with no model call.
- The chat history keeps a short record of the plan (each step's tier, model and result) and the reply, so a follow-up question knows what happened without paying for every step again.

**When a step has trouble:**

| What happens | What Optimux does |
| --- | --- |
| A step says it's done, but a file it was planned to create doesn't exist anywhere in the project | Not accepted: the model is told which files are missing and goes on; if it keeps failing, the usual escalation follows |
| A step answers in text instead of doing the work ("Shall I write the file?") | It is told the plan is approved and to do the step; after two such answers, it counts as stuck |
| A Simple step reaches its step limit or repeats the same call | That step only continues on Complex (escalation); the next steps keep their tier, and the chat doesn't move to Complex |
| It is still stuck on Complex | The plan pauses: **Try step N again** (on Complex), **Skip step N**, or **Stop the plan** |
| A step says it can't be done (blocked) | The plan pauses with its reason, with the same three buttons |
| A model fails (outage, quota) | The step moves to the other tier once; if that fails too, the plan pauses |
| You press **Stop** | The plan pauses; **Resume** does the cut step again |
| The budget blocks | The plan pauses; raise the budget, then **Resume** |
| Optimux restarts mid-plan | The plan shows "Interrupted by a restart at step N" with **Resume** |

Nothing is undone automatically: a step that stops halfway may leave files changed, which its result and the reply list. Usage counts each step's calls under the Simple or Complex role, with the plan and step they belong to.

## Models

### Adding a model

In **Dashboard → Models → Add a model**:

1. **Provider**: OpenAI, Anthropic, Google (Gemini), xAI, Mistral, DeepSeek, Groq, OpenRouter or Ollama (local). "✓ key saved" means its key is already there.
2. **Model**: the provider's models, cheapest first, with input and output price per million tokens and the context size. By default it shows only models that can use tools (the Simple and Complex roles run commands, which needs them) and hides models the provider has retired. Until you refresh the provider's models (below), the list is LiteLLM's and can include models the provider has switched off. Some cloud models are listed at **$0**: that can be a model the provider really serves for free (Google's Gemma models, for example) or an experimental one already switched off (Test then says "model not found"). They show "listed at $0, unconfirmed", at the end; after **Refresh <provider> models**, the ones your key can use show as **free**, first. A model with no price at all shows **—** ("price not listed"). With Google, a key from a project without billing gets the free tier on many models, within rate limits; the prices shown, and the costs Optimux counts, are the paid ones.
3. Check the price tiles (input, output, cached input, context, tools, reasoning), and the **display name**.
4. **API key**: a key belongs to a provider, not to a model: once your OpenAI key is saved, every OpenAI model uses it, and the form says "✓ saved". When it's missing, the field is required (with a link to get one). Ollama needs none. Keys are stored in `~/.optimux/secrets.env`, readable only by you, never in the repository.
5. **Use my own prices** only when yours differ (a discount) or the model is new and the list doesn't know its price yet.

Below the form, **Prices** lists every model of the provider in a table you can sort by input or output price, context size or name.

**Other** keeps the free form for any model LiteLLM can route (`together_ai/…`, `bedrock/…`): the model ID with its provider prefix, an optional **Base URL** (below), the key variable, the key, and prices only to override LiteLLM's list.

The **key variable** is the name your key is saved under in `~/.optimux/secrets.env` (`GROQ_API_KEY=…`). Optimux fills it in from the model ID (`groq/…` → `GROQ_API_KEY`) or from the Base URL (`https://api.apmix.ai` → `APMIX_API_KEY`); you can change it. Models with the same key variable share one key: type it once, and leave the API key empty for the next model. A different name gives a model its own key, for example from a second account: `GROQ2_API_KEY` (a name must end in `_API_KEY`, `_KEY` or `_TOKEN`, so `GROQ_API_KEY_2` isn't accepted). The form says which models already use the name you typed. Leave it empty only for local models that need no key.

### Providers that aren't listed (proxies, resellers, your own server)

Some services sell access to known models through their own server: OpenRouter-style gateways, resellers, a company proxy, or your own vLLM or LM Studio server. They give you a key and a **base URL**. In **Other**:

1. **Model ID**: the model name the service uses, with the prefix of the format it speaks. A base URL ending in `/v1` usually speaks the OpenAI format: `openai/<their model name>`. A service that offers an "Anthropic base URL" speaks Anthropic's format: `anthropic/<their model name>`.
2. **Base URL**: the address they give you, for example `https://api.apmix.ai/v1` (with `openai/…`) or `https://api.apmix.ai` (with `anthropic/…`).
3. **Key variable**: proposed from the host (`APMIX_API_KEY`). A key is never shared between different servers: Optimux refuses `ANTHROPIC_API_KEY` for a model behind another server, because that would send your Anthropic key there. A model with a base URL also never falls back to the provider's default key.
4. **Prices**: their prices per million tokens, or 0 and 0 for a free allowance or your own server.

Before you add a model behind someone else's server, the form shows what that means, and asks you to confirm:

- **Privacy:** everything you send this model passes through that server: prompts, project files, command output, memory. Optimux can't see or limit what they keep. Use a service you trust with that code.
- **Reliability:** a reseller can be slower, change or stop the service, or serve a different model than its name says; some resold access may not be allowed by the model maker's terms.
- **Cost:** Optimux can't know what that server charges, so it never uses LiteLLM's price list for it. Without your prices, the cost shows as **unknown** and budgets can't count it.

The model card shows **↪ via <host>**, so you always see which models go elsewhere. A server on your own machine or network (`localhost`, `192.168.…`) gets only the note about prices. `http://` to a server on the internet sends your key and code unencrypted: use `https://`.

### Where the prices come from, and the online catalog

The model list and prices come from the price list of LiteLLM (the library Optimux uses to talk to providers), shipped with Optimux: **no network is needed**, and it is as fresh as your Optimux version. Providers change prices, so check their pricing page before relying on a number.

**Online catalog** (off by default) lets the Models screen go online, **only when you click Refresh**; nothing runs in the background:

- **Refresh prices** downloads LiteLLM's public price list from GitHub (`raw.githubusercontent.com`). Providers don't publish prices through their APIs; this list is what LiteLLM itself uses. Costs in Usage use the new prices from then on, also after a restart. Prices you set on a model still win.
- **Refresh <provider> models** asks that provider (for example `api.openai.com`), with your own saved key, which models your account can use: the list then marks them ("Your key") and adds brand-new models the price list doesn't know yet. Ollama is asked on this machine, so it works with the online catalog off.

**Your limits** (in the Prices table, under the chosen model, and on each model card): how many requests and tokens your key may use per minute or per day. No list has them, because they depend on your account and its tier. Most providers send them back with every reply, so Optimux shows them after the first call to a model (**Test** or a chat), without any extra request. Google sends none: Optimux learns a Google limit only when it is hit (the error names it, for example "15 requests/min, free tier"), and links to Google's rate limits page.

### Each model card

- **Status**: *ready*, *needs key*, *test failed*, or *cooldown* (temporarily skipped after errors).
- **Test** makes a tiny real call (a few tokens) to check the ID and key. A successful test also clears a cooldown.
- **Key** lets you replace the key; the bin deletes the model (its key stays in `secrets.env`).
- **Edit** (*v0.8*) opens the model's form in its card: the name, the **model ID**, the key variable, a new API key (empty keeps the saved one), the base URL and your own prices (empty: LiteLLM's price list). Change the ID to try another model without adding a new card: **Routing** and the projects that used the old ID follow the new one, and the card says which. Its thinking level stays. **Esc** or **Cancel** closes it.
- **Duplicate** (*v0.8*) opens the same form for a new model with the same settings (key, server, prices, thinking): give it another model ID. The original stays as it is.
- **Thinking**: how much the model reasons before answering: *Default* (the provider decides), *Minimal*, *Low*, *Medium* or *High*. More thinking means more output tokens, more cost and more time, and usually better results on hard tasks. A note tells you when LiteLLM doesn't list the model as supporting it. Newer Claude models (Sonnet 5 and later, Opus 4.7 and later) may think even on *Default*, but then Anthropic **hides the text**: the chat shows only "Thinking: N tokens (the model didn't share the text)". Pick a level (*Low*, *Medium*…) to get a readable summary of the thinking. You pay for the full thinking either way; the summary costs nothing extra.

### Cooldowns

When a provider says your quota is used up, or errors keep coming after a retry, the model goes into **cooldown**: Optimux skips it (and uses the other tier) instead of paying for failing calls. Quota cooldowns last until the provider's retry time (30 minutes when it gives none); other errors one minute. You see them on the model card and in **Dashboard → System**, where you can **Clear** them. A server restart clears all.

### Local models

Ollama models (`ollama/...`) cost nothing per token. They work for simple chat, but small local models are often unreliable at tool use (running commands step by step), so use them with care as executors.

## Commands, approvals and safety

### What the model can do

The model has a terminal tool: it proposes a shell command, you approve it (at the default level, Supervised; see *Autonomy levels* for when it runs without asking), Optimux runs it in the active project and gives the output back to the model. Each command stops after **120 seconds** by default (**Dashboard → Execution → Timeout**, from 10 seconds to 30 minutes). Servers and watchers that never end should be started by you.

### Files changed

After a reply that ran commands or changed files, a **Files changed** box under it lists what changed, from git: `+12 −1` for an edited file, `new, 23 lines`, `deleted`. A file that was deleted, or lost half of its lines or more (for example `285 → 0 lines`), is shown first and in **red** with ⚠, because that is how a broken edit usually looks, even when the reply says it's done. Two more cases get the same warning: a **file of secrets** (`.env`, `*.pem`, `*.key`, `id_rsa`…) that git now sees, because a Push would include it (delete it, or add it back to `.gitignore`); and a **`.gitignore` that lost rules**, with the rules it lost (*No longer ignored: .env, __pycache__/*), since git may now see files it ignored before. It costs nothing (no model call) and doesn't touch what you staged with `git add`. It compares with the files as they were just before the reply's first command, so changes you make yourself meanwhile appear too; files your `.gitignore` excludes don't. A project without git gets no list (`git init` in the project makes it possible). The list is also in the chat export.

### Writing files

To create or change a file, the model uses two file tools instead of shell commands, so a file is never left half-written or emptied, and no quotes get lost on the way:

- **write_file** creates a file or replaces a whole file.
- **edit_file** replaces one exact piece of text. It must appear exactly once in the file; if the model copied it wrong (0 matches) or too short (several matches), nothing changes, and you see the refusal in red in the chat, so a missed edit can't pass as done.

Two more checks catch a model that garbles a file before you are even asked:

- **write_file can't cut a long file in half.** Replacing a file of 20 lines or more with half its lines or fewer is refused; the model is told to use edit_file. A small model once rewrote a 783-line stylesheet from memory and kept 296 lines.
- **Mangled characters are refused.** New text with control characters or emoji escape codes (like `\ud83d`) that the file didn't have is refused. Small models sometimes escape special characters (—, ©, emoji) wrongly, and the file would get garbage.

You approve each change with its diff, like a command (at Checkpointed and Autonomous it runs without asking, except a whole-file rewrite of an existing file at Checkpointed; see *Autonomy levels*). Optimux writes the file itself: only inside the active project (never in `.git`, never through a link that leads outside), only UTF-8 text up to 1 MB, and in one step (a temporary file renamed over the old one). A file keeps its permissions. If the file changed after you were asked, nothing is written and the model is told to read it again. In the chat a change shows as one line, like `✎ edit site/index.html (+1 −1)`, with its diff below. The tools are offered only when a project is active.

### Scope

- Commands start in the active project's folder (or the Workspace folder when no project is selected).
- Before you approve, Optimux checks every path in the command. If any points outside the project, you see a red **Outside the project** warning, and it asks at every autonomy level. Scripts inside skill folders are allowed.
- The approval box shows **🔒 sandboxed** or **not sandboxed**, so you always know what an approved command can reach.

### The sandbox

Without the sandbox, an approved command can do anything your user account can: read your home folder, change other projects, delete files anywhere you can. The **sandbox** confines every command the model runs, using **bubblewrap** (Linux):

- only the **working folder** can be changed: the active project, or the Workspace folder when no project is selected;
- the rest of the system is **read-only**, so compilers, interpreters and tools keep working;
- your **home folder** and Optimux's own folder (keys, token, chats, memory) are **hidden and read-only**: writing there fails right away with *"Read-only file system"* (it never seems to work and then vanishes); your global skills stay readable;
- `~` inside a command is a **scratch folder** (with your `~/.gitconfig`), so tool caches like pip's and npm's work; it's emptied after every command;
- `/tmp` is private and empty for each command, other processes are invisible, and Docker's socket isn't reachable;
- the **network** is allowed by default on your own computer (for `pip install`, `npm install`, git over HTTPS) and **off by default on a server**; you can change it either way.

**Turning it on.** Install bubblewrap (`sudo apt install bubblewrap` on Debian/Ubuntu, `sudo dnf install bubblewrap` on Fedora), then tick **Dashboard → Execution → Sandbox**. The page checks that bubblewrap really works on your machine before it lets you turn it on.

**It fails closed.** If the sandbox is on but bubblewrap stops working, commands are **refused** with an explanation; they never silently run unprotected.

**What changes for you:**

| | Without sandbox | With sandbox |
|---|---|---|
| Change files in the project | Yes | Yes |
| Change files elsewhere | Yes | No |
| Read your home folder (SSH keys, other projects, Optimux's keys) | Yes | No |
| Use system tools (python, node, git, gcc…) | Yes | Yes |
| A virtualenv **inside** the project | Yes | Yes |
| A virtualenv or library **outside** the project | Yes | Only if listed under *Extra read-only folders* |
| `pip install --user`, files in `~` | Kept | Go to the scratch `~`, thrown away after the command |
| Write to your real home or another project by its path | Yes | No: *Read-only file system* |
| git push/pull over SSH | Yes | No (SSH keys are hidden); use HTTPS or run it yourself |
| Network | Yes | Yes on your computer, no on a server, unless you change it |

**Extra read-only folders** (Execution → Sandbox) lets a project see things it needs outside its folder, such as a shared library it imports or a virtualenv, without being able to change them. Optimux's own folder and whole home folders are refused there.

**On a server.** If anyone but you can reach Optimux (a VPS, a shared machine), start it with `OPTIMUX_SERVER=1` (see *Running on a server*). To only force the sandbox on, without the rest of server mode, use `OPTIMUX_REQUIRE_SANDBOX=1`:

```bash
OPTIMUX_REQUIRE_SANDBOX=1 uvicorn optimux_backend.main:app --host 127.0.0.1 --port 8000
```

Either way the sandbox is always on, and nobody can turn it off from the Dashboard, even with the access token.

**What it can't protect:** the project itself. A command can still change any file in the project, including scripts, `Makefile`s and git hooks (`.git/hooks/`) that *you* may later run outside Optimux with all your permissions. Review changes (`git diff`, `git status`) before running project scripts yourself, and keep projects under git so you can undo.

**Not covered by the sandbox:** the project actions (create, archive, GitHub repository) are fixed commands run by the server itself, each one confirmed by you; they don't go through the sandbox. The GitHub token is given only to these, never to model-run commands.

### Autonomy levels

*New in v0.8.* **Dashboard → Execution → Autonomy** sets how much the models may do without asking, with a default and, if you like, a level for each project:

| Level | Runs without asking | Still asks |
|---|---|---|
| **Supervised** (the default) | nothing | every command and file change |
| **Checkpointed** | file changes and ordinary commands inside the project | commits and other git history (merge, rebase, reset…), a whole-file rewrite of a file that already exists, and the hard limits |
| **Autonomous** | also commits and whole-file rewrites | the hard limits |

The **hard limits** ask at every level: publishing (`git push`, `gh`), deleting or discarding files (`rm`, `git clean`, `git checkout -- .`…), installing or removing software (`pip install`, `npm i`, `apt`…), using the network (`curl`, `git clone`…), changing the system (`sudo`, services, `kill`), paths outside the project, and commands Optimux can't read before they run (`eval`). Creating and archiving projects always ask too, and budgets still block.

- A command or change that ran without asking is marked **auto · Checkpointed** (or Autonomous) in the chat, with its output or diff as usual, and counts as approved in the task records.
- **Projects with their own level** lists only the projects that don't follow the default. **Configure a project…** gives one its own level; **Use default** puts it back. A project's level can also be set on its **Project** page.
- With **no project open** (the Workspace), everything asks.
- The check reads the command's words before it runs. It is a guard against a model doing these things by accident, **not a security boundary and not a sandbox**: a script the model writes and runs can still do whatever its code does. Combine a freer level with the **sandbox**, and use it on projects you can restore from git.
- **On a server** (`OPTIMUX_SERVER=1`), Checkpointed and Autonomous apply only while the sandbox works; if it doesn't, every project is Supervised and Execution says why.
- **Updating from an older version:** with the old *Auto-approve* setting on, the default is Checkpointed until you choose one (it says so in Execution); with it off, Supervised. Auto-approve used to run every command except paths outside the project; now the hard limits ask again.

### What commands see, and their limits

Commands get only a few basic variables from the server's environment: `PATH`, `HOME`, `USER`, `SHELL`, `LANG` and `LC_*`, `TERM`, `TZ`. Everything else is left out, so a command like `env` (or an instruction hidden in a file) finds no keys or tokens. If a project needs more (`VIRTUAL_ENV`, `JAVA_HOME`…), add the names in **Execution → Command environment and limits**. Keys Optimux keeps in `secrets.env` can never be added.

The same card sets **limits per command** (0 = none):

| Limit | Default | Notes |
|---|---|---|
| Memory (MB) | 0 | Caps address space. Node, Go and Java reserve much more than they use, so leave it at 0 unless you need it. |
| File size (MB) | 1024 | The largest file one command can write. |
| Processes | 0 | Counts every process of the server's user, Optimux included, so set it well above what Optimux runs (a few hundred). |

Open files are always capped at 4,096 and core dumps are off.

**Timeout (seconds)** is how long a command may run before Optimux asks about it: 120 by default, from 10 to 1800 (30 minutes). The approval box can set another limit for one command (10 min, 30 min or none).

**At the limit, nothing is lost.** The command **keeps running** while a box asks: **Wait N more** (asks again at the next limit), **Wait until it ends** (no more questions; Stop still works) or **Stop it**. If nobody answers, it waits one more limit and then stops, so a hung command can't run forever while you're away. A stopped command ends with exit code 124; what it printed until then is kept, and the model is told why and not to retry. **Stop** ends a command at any time. Plan steps and skills work the same way. On a server, the systemd unit in `deploy/` limits Optimux as a whole as well.

**Long output is cut in the middle.** The model sees a command's output again at every following step of the reply, so one huge output (a log, a minified file, `npm ls`) could cost more than the rest of the task. Optimux keeps the first 8 KB and the last 16 KB of the output (2 KB and 4 KB of the error output) and puts a note in between that says how much was cut and tells the model to look at a part with `grep`, `head`, `tail` or `sed -n`. The chat shows the same text with an **output cut** label. The rest is never kept, so a command that prints gigabytes can't fill the server's memory either. When a command times out, what it printed until then is kept too.

### Secrets

- API keys, the access token and the GitHub token live in `~/.optimux/secrets.env` (mode 600), never in your repositories.
- Your password is stored only as a scrypt hash in `~/.optimux/auth.json` (mode 600), together with the two-step secret if you turned it on.
- Commands get an allow-list of variables, not a copy of the server's environment (see *What commands see, and their limits*), so a command like `env` can't leak keys.
- Automatic memory updates are told never to store secrets.
- **Saved keys are hidden in output.** If a file a command prints holds the exact value of a saved key (a project `.env`, a config file, or `secrets.env` itself when the sandbox is off), the output shows `••••(ANTHROPIC_API_KEY)` instead, marked **🔒 key hidden**. The chat, the history and the model never see the value. File changes show keys the same way in their diffs. Only exact values (8 characters or more) of the keys in `secrets.env` and of key-like variables of the server's environment are hidden, so git hashes and other long strings stay readable; server addresses (`…_API_BASE`) aren't secret and stay visible.
- **Also in your messages and the model's replies.** If you paste a saved key into the chat, it is replaced by `••••(NAME)` before anything sees it (the Conductor, the model, the history), and the chat says so. If a model writes a saved key in a reply (for example one pasted in an old chat), the reply shows and stores the mark instead, even when the key arrives in pieces. Everything sent to a model is checked once more right before the call, so a key in a chat stored before this version doesn't reach a model either. Chats, plans and memory history stored before v0.5.1 are cleaned once when Optimux starts (after the daily backup), and again whenever you save a new key; until then they're hidden whenever a chat is opened or exported. Older daily backups and snapshots keep what they had: daily backups are replaced within 14 days, and you can delete old snapshots in **Dashboard → Backups**. So never paste a real key in the chat: save it in **Dashboard → Models**.
- **A model can keep a key, never place one.** When a model edits or rewrites a file that holds a key, it may leave the `••••(NAME)` mark where the key already is, and Optimux writes the real value back there. Adding a mark anywhere else (a new file, a second copy, another line) is refused, so a model can't put a key it was never shown into a file. To add a key to a project file, type it in yourself.

## Memory

Memory is plain Markdown, sent to the model with **every request**, so it knows who you are and how your project works without being told again. There are three files:

| File | What goes in it | Changed by |
|---|---|---|
| **Personal** | Your name, language, how you like answers | You, or the model when you ask it to remember |
| **Professional** | Coding style, commit habits, general rules | You, or the model when you ask |
| **Project** | Build/test commands, stack, structure, conventions, decisions, known issues of the active project | You, the model when asked, and **automatic updates** |

Edit them in **Dashboard → Memory**. To have the model save something, just say it: *"remember that I prefer pytest over unittest"*.

> Memory costs tokens on every single model call. Short, precise memory is cheaper **and** works better than long memory.

Each memory file can hold up to **20,000 characters** (about 5,000 tokens on every request). The editor shows the count; a longer text is refused with a message, and so is a model's "remember this" that would go over it. Undo and restoring a snapshot can put back an older, longer file. Files are written in one step, so a crash or a full disk never leaves a half-written memory file.

### Automatic project memory

When a chat ends (New chat, opening another chat, switching project, closing the page, or after the idle time you set, 10 minutes by default), the Simple model reads what is new in that chat and rewrites the project memory with durable facts only, in fixed sections and under about **1,500 tokens**. It ignores one-off details, guesses and secrets, and changes nothing when the chat taught nothing new. Workspace chats and very short chats are skipped. Personal and professional memory are never changed automatically.

- The header pill shows the update while it runs, and a toast shows what changed, with **View changes** and **Undo**.
- **Dashboard → Memory → Project** has the on/off switch, the idle minutes, **Update now from the latest chat** (reads that whole chat again, which also works after an undo), the size bar, and the typical cost per update.
- **History** lists every change to project memory (automatic, yours, the model's, undos) with its cost, a coloured diff (**Changes**) and **Undo**. An undo is itself recorded, so it can be undone too.

## Skills

A **skill** is a reusable set of instructions (and optionally scripts) for a task you do often: running the tests, writing a commit message, preparing a release.

### Running a skill

Type `/` and pick it, or type its name: `/run-tests`, optionally followed by what you want: `/run-tests only the integration tests`. The reply shows *Skill: run-tests (you asked for it)*.

### Modes

Each skill is **Manual** or **Auto**, switched on its card in **Dashboard → Skills**:

- **Manual** (the default): runs only when you type `/name`. It is never added to your prompts, so an idle manual skill costs **nothing**.
- **Auto**: its name and description (about 30 tokens) are added to **every** request, so the Conductor or the model can pick it by themselves. Convenient, but you pay for it on every model call, used or not.

The **When skills run** switch at the top of the Skills page decides what is allowed:

- **Off**: no skills at all; `/name` is refused.
- **Manual only**: nothing is listed; `/name` works.
- **Auto allowed**: Auto skills are listed. The page shows what the listed skills add to each model call.

### Writing a skill

A skill is a folder with a `SKILL.md`:

```markdown
---
name: release-notes
description: Write release notes from the git log since the last tag.
mode: manual        # manual (default) or auto
tier: simple        # optional: simple or complex
max_steps: 6        # optional: step limit while the skill runs
thinking: low       # optional: default, minimal, low, medium, high
---
## Steps
1. Find the last tag with `git describe --tags --abbrev=0`.
2. List commits since then with `git log <tag>..HEAD --oneline`.
3. Group them into Features, Fixes and Other.

## Rules
- Don't push or tag anything unless asked.
```

- The **description** is required: it tells the model when the skill applies.
- **tier**, **max_steps** and **thinking** override the normal settings while the skill runs, so a skill can be kept cheap.
- Other files in the folder (scripts, templates) are listed for the model; scripts run through the normal approval.
- **Global** skills live in `~/.optimux/skills/<name>/`; **project** skills in `<project>/.optimux-skills/<name>/` (a project skill with the same name wins).

Create them with **New skill** (starts from a template) or **Save as skill** under a reply: the Simple model drafts a skill from that chat (one paid call; the dialog shows the typical cost), and you review it before anything is saved. **Remove** moves a skill to `~/.optimux/legacy/skills/`; nothing is deleted.

Two starter skills are added on first start: `run-tests` and `commit-message`.

## Costs, usage and budgets

### How a cost is counted

Every model call is billed by tokens:

- **Input**: everything sent to the model: instructions, memory, listed skills, the conversation so far, command outputs. Usually the biggest part.
- **Cached input**: input the provider has seen recently in the same order. It costs a fraction of the normal price. Optimux keeps prompts stable (same instructions first, memory next) and marks them for caching where the provider needs it (Anthropic), so long chats get cheaper per step.
- **Output**: what the model writes, **including thinking**.

The price per token comes from your model settings or LiteLLM's price list. When a price is unknown, costs show with a **+** ("at least this much").

### Where you see costs

- **Live**, under a running reply (**So far:**), and on the usage line of every reply.
- **In the header**: the active project's month (and budget).
- **Dashboard → Overview**: today, this month, the cache-hit rate, output and thinking, **Cost per day** for the last 30 days (with its own project filter), budgets, recent chats and **Model status**: every model with its status (ready, needs key, cooldown, test failed) and the roles it plays as small badges (CONDUCTOR, SIMPLE, COMPLEX); a badge opens Routing.
- **How the charts read** (*v0.8*): one colour, no legend, and as little text as possible: the peak value on its line and the first and last dates. A chart starts on the first day with data and runs to today; a day without calls is an empty column. Hover a column, tile or dot (or move to it with **Tab**) for its details, the models first. A chart's own filter is the *All projects* button at its top right: it keeps its size whatever you pick (a long name is cut; hover it for the whole name), and its list opens over the page, with a filter box when there are more than 8 choices. The keyboard works too: **↓** opens it, **↑** **↓** move, **Enter** picks, **Esc** closes.
- **Tooltips** (*v0.8*): hover a button or a name (or reach it with **Tab**) for a short explanation in a box styled like the app.
- **Charts | Details** (*v0.8*): Usage and Performance open on **Charts**; the switch next to the page title shows **Details** (the tables and notes) instead. Each page remembers its choice in this browser and in the address (`#/dashboard/usage/details`).
- **Dashboard → Usage → Charts**, the last 30 days, each with its own project filter:
  - **Cost per day** (or **Calls** per day, with the switch above the filter): one column per day, the models in the tooltip.
  - **Tokens per day**: one model at a time (pick it at the top right), a dot per day, input, output and cached tokens in the tooltip.
  - **Cost by model** and **Cost by role**: treemaps, each tile sized by its cost, its name and cost inside when there is room; hover for the calls and its share.
  - **Cost by project**: a treemap across all projects (no filter).
- **Dashboard → Usage → Details**: totals for today, 7 days, this month or all time, broken down **by project, role, model, skill**, plus **skill drafting** and **memory updates**, with calls, input, cached, output, thinking, cost and average time. *Roles* are who made the call: `conductor`, `simple`, `complex`, `override` (a model you picked), `curator` (memory updates), `skill_draft`, `test`, and since v0.8 `scout`, `planner` (plan mode) and `commit_message`. The last one isn't a routing role but a job: the Simple model writing a commit message when you click *Write it for me* in **Push…**.
- **Task records** (bottom of Dashboard → Usage → Details): one row per request you send (a message, **Escalate**, or a plan's Run): the tier and model, what the Conductor decided, whether it escalated and why, how it ended (`ok`, `step_limit`, `stuck`, `stopped`, `error`, `provider_error`, `budget_paused`, or `plan_<status>`), steps, calls, cost, time (and, since v0.8, how long it waited for your answers and how often: `wait_ms`, `waits`), files and lines changed, commands approved and rejected, the skill and the plan. **No message text**: the chat keeps it, and the `session` column links them. **Download CSV** exports them all; **Delete all…** removes them (chats and usage stay). They are kept on this machine for routing that learns from outcomes later; nothing is sent anywhere.
- **👍 / 👎** under each finished reply: one click rates it, a second click clears it. The rating goes into that request's record and comes back when you reopen the chat.
- **Dashboard → Performance**: cost, speed and call success of every model, per project (see below).
- **History**: the cost of every chat.

### Model performance

**Dashboard → Performance** answers one question: *which model gives you the most for your money?* Pick a period (7, 30 or 90 days, or all time) at the top; it applies to everything. Every chart and table has its own project filter at its top right (*All projects* or one project), as on the Usage page; while another project loads, the card keeps the old one, dimmed. A project with no calls in the period leaves the **Totals** tiles in place, dimmed, with a note next to the title. **Charts** has every chart, What routing saved with its tables; **Details** has the **Totals** tiles, *What stands out*, working time per project, **By Models** and **By Role**. Hover any bar, dot or cell for its numbers.

- **What routing saved** (top card): what you **spent**, what the same calls **would have cost** if every one had gone to the Complex model, and the difference, **saved (est.)**, in dollars and percent. It is an **estimate from prices**, not a measured saving for the same result: the card says so under the numbers. The chart shows both per day (per week for long periods), from the first day with calls, with only the peak value and the first and last dates; the shaded gap between the two lines is the saving. Tables under it split it by role and job (left, one under the other) and by project (right). **File work (est.)** (*v0.8*) shows two more rows: **Reading files**, the share of what was sent to the models that is the output of commands that only read or search (`cat`, `sed -n`, `grep`, `ls`, `git diff`…; a file read once is sent again with every later step, and that is counted), and **Writing files**, the share of their answers that is files written. They are part of the roles above, not extra, and an estimate by size; hover a row for the split between Simple and Complex. Calls from before this was measured are left out, and Scout is not in it (its whole row in *By role* is reading). Read it like this:
  - The reference is the Complex model **at the time of each call**, so changing models later doesn't rewrite the past. A project with its own Complex model (*v0.8*) is compared with that one.
  - The **Conductor** counts as pure extra cost (without routing it wouldn't run), so its row shows a negative saving.
  - It assumes the Complex model would have used the same tokens, and it compares prices only, not quality or speed.
  - When a model gets stuck and hands over to Complex (or you press **Escalate**), its calls in that request count as pure extra cost: with everything on Complex they wouldn't have happened. Escalations from before v0.6 can't be linked to their calls, so they are only counted in the note.
  - Calls made before v0.6 are **estimated** with today's Complex model and prices; calls with an unknown price are **not measured**. The note under the card counts both.
  - It doesn't show whether routing gave results as good as the Complex model would have: when you ask again because a cheap model's work wasn't right, those calls are compared with the same tokens on Complex, as if Complex would have needed the second try too; a task left unfinished isn't counted against it at all. Measuring that needs runs of the same tasks both ways: see [docs/evaluations](https://github.com/optiware-ai/optimux/blob/main/docs/evaluations/README.md) (EV-001, not run yet).
  - **Dashboard → Overview** shows the same figure for this month in the **Est. saved · month** tile.
- **Working time** (*new in v0.8*): how long Optimux worked on your requests, from your message (or **Escalate**, or a plan's Run) to the end of the reply. Each approval counts as **2 s**, however long the box waited for you, so the time you spend deciding isn't counted as the models' work; the real waiting is shown apart (*you waited …*). The tiles show the total, the number of requests and their average, the time of every model call in the period, and the approvals. The columns show the working time per day (per week for long periods), from the first day with a request; hover a column (or move to it with **Tab**) for its parts: **Models** (the request's model calls), **Commands and tools** (the rest: running commands, reading and writing files, Optimux itself) and **Approvals**. Across all projects, **Details** has a table per project. Working time is kept in the task records, so it starts with v0.8, and **Delete all…** task records removes it too.
- **Totals** (Details): what you spent, how many calls, the average cost of a call, the median latency and the **call success** (below). A **+** after an amount means some calls have no known price, so the real total is higher; add the price in **Models**.
- **What stands out** (Details): a few plain sentences: which model takes most of the money, how much more one call costs on the dearest model than on the cheapest, the fastest model, and which model got stuck or failed most. When a figure comes from fewer than 20 calls, it says so: don't judge a model on a handful of calls.
- **Spending per day, by model:** stacked columns, one colour per model. **Calls** shows the number of calls instead. Long periods are grouped by week.
- **Price and speed:** each model is a dot, its cost per call against its median latency, both on log scales; a bigger dot means more calls. **Lower left is cheap and fast.** A model far up and right is a candidate to replace.
- **Who does the work:** for each role (Conductor, Simple, Complex, memory updates…), its share of the calls next to its share of the spending. This is routing at work: it pays off when the cheap roles carry most of the calls for a small part of the money. Hover a role to see which models played it.
- **How long a call takes:** the line runs from fast calls (p10: 10% were faster) to slow ones (p90: 90% were faster), with the median as a dot. A long line means an unpredictable model. On the right, the output speed in tokens per second (the median over answers of 20 tokens or more).
- **What the tokens are:** for each model, how much was cached input (cheapest), new input, output and thinking (dearest). A low cached share on a model you use a lot is worth a look.
- **Where the money goes** (all projects): every project is a row and every model a column, with the spending in each cell (lighter means more), each project's total on the right and each model's total at the bottom. Hover a cell for its share of the project and of the model.
- **Three scatterplots** (*v0.8*), a dot per model: calls against cost, tokens against cost, and calls against tokens. Each axis says what it is and its largest value; hover a dot for the model and its cost per call (or per 1,000 tokens, or tokens per call). A model far above the others costs more for the same work.
- **Answer quality and response time**, **Answer quality and cost** (*v0.8*): two bubble charts built from the 👍 / 👎 you give under replies. Each bubble is a model in the role it did the job in (blue Simple, amber Complex): how high it sits is the share of its rated answers that got 👍; how far right is the median time of those requests in the first chart, their median cost in the second; a bigger bubble has more rated answers. Upper left is what you want: good and fast, or good and cheap. Each chart has its own project picker. The time and the cost are those of the whole request (an approval counts 2 s; the Conductor's call is in the cost), and an answer the Complex model finished after the Simple one got stuck counts for the Complex model. A model with one or two rated answers says little: rate more before you change a model on it.
- **By Models** (Details): the same numbers as a table; click a column to sort. **Rated 👍** (*v0.8*) is your own verdict, beside the provider's Call success: the share of the model's rated answers that got 👍, how many you rated, and each role apart when it was rated in more than one. Pick a project at the top of the table to see it for that project. **$ / 1K out** is what a model cost for every 1,000 tokens it wrote, its input included: the price of its work. **Call success** is the share of calls the provider answered without an error, every failed attempt counted (retried ones too): a successful call doesn't mean the answer or the task was right. Failures are recorded since v0.5, so only calls made since then count (from the first error, escalation or request record, whichever is earliest); **unavailable** means no call in the period can be judged. The API and exports keep the name `reliability`. **Stuck** counts escalations: the model hit the step limit or repeated itself, and the Complex model took over.
- **By role and job** (Details): calls and cost per role, with the models that played it (hover a name for what it is). **Roles** answer your chat requests: Conductor, Scout, Simple, Complex, Planner, Chosen by you. **Jobs** are model calls outside a request: *Memory updates* (automatic memory updates), *Tests* (the Test button in Models), *Skill drafts* (Save as skill), *Commit messages* (✨ Write it in **Push…**). **Usage → Details** and *What routing saved* split them the same way. Push and Update themselves call no model, so they cost nothing and aren't counted here.

How it's measured: latency is the time from the request to the last token, thinking and tool calls included. Failures and escalations are recorded from v0.5 on: older calls are left out of call success, and older periods show no escalations. A model keeps its colour when you change the filters (colours follow all-time spending; after the 8th model, the rest are grey "Other" in the charts but listed in the table). Models are named without their provider (`claude-sonnet-5`, not `anthropic/claude-sonnet-5`); hover a name to see the provider, the server for a model with its own Base URL, and the full model id. When two models would read the same (the same model from two providers), the provider is added to the name. Everything is computed from this machine's own records.

### Budgets

In **Dashboard → Budgets**, give each project a monthly limit in USD and choose what happens at 100%:

- **Block**: new requests are refused and a running one is paused, with a **Raise budget** button.
- **Warn**: only notes appear; nothing stops.

A note appears at 80% either way. Budgets follow the calendar month. Calls without a known price can't be counted, so set prices for every model you use.

### Cost warnings

Some buttons call a model besides your chat messages. **Dashboard → Budgets → Cost warnings** decides whether Optimux warns you first, with an estimate from your own past calls ("≈ $0.0012 per update, average of your last 4"):

- **Warn me before "Update memory now"**.
- **Warn me before "Escalate ↑"** (the estimate is per call; a reply usually takes a few).

Each warning has a *Don't warn me again* box; turn warnings back on here. **Save as skill** always shows its cost in its own dialog. These switches only control the warnings, never the features themselves.

## How to spend less

Most of the cost is **input tokens resent on every step**. The levers below are ordered roughly by impact. None is mandatory; pick the balance of cost, speed and reliability that suits you.

### Biggest savings

- **Start new chats often.** Every step resends the conversation. When you change subject, click **New chat**: the next request starts small again. (Project memory carries the important facts over.)
- **Use a cheap Simple model** and keep the Conductor on: most requests never need the expensive model.
- **Keep memory short.** Every line of Personal, Professional and Project memory is paid on every model call. Remove what isn't useful; watch the size bar.
- **Keep skills Manual**, or set the global skills switch to *Manual only*. Each Auto skill costs about 30 tokens on every call.
- **Lower thinking** on models where you don't need it (**Models → Thinking: Minimal or Low**), especially the Conductor and Simple models. Thinking tokens are billed as output, the most expensive kind.

### Good habits

- **Ask questions as questions.** "How do I run the tests?" gets an explanation; "run the tests" runs them. Fewer steps, fewer tokens.
- **Be specific**: name the file or function. The model needs fewer exploratory commands.
- **Use `/simple`** for chats you know are easy, and `/complex` only for chats you know are hard, so the Conductor doesn't have to guess.
- **Watch the So far line**, and **Stop** (Esc) a reply that is going the wrong way; then say what you want instead.
- **Set step limits** in Execution: a lower Simple limit escalates sooner (pricier model, fewer wasted cheap steps); a lower Complex limit pauses big tasks for your OK.

### Background costs

- **Automatic memory updates** cost one Simple call per finished chat with something new (usually a fraction of a cent; the Memory page shows your average). Turn them off in **Memory → Project** and use **Update now** when you want one.
- **Conductor: Off** saves one small call per message, at the price of hard tasks starting on the weaker model.
- **Test** on a model and **Save as skill** each make one call.

### Safety nets

- A **budget with Block** on every project means a runaway task can't surprise you.
- **Cost warnings** stop expensive buttons from being clicked by accident.
- Set **prices** for every model, so nothing shows up as "+" (unknown).

## Dashboard reference

| Section | What you find there |
|---|---|
| **Overview** | Today and this month, cache-hit rate, output and thinking, cost per day (30 days), budgets, recent chats, model status with roles. |
| **Usage** | **Charts**: 30 days of cost or calls per day, cost by model, role and project, tokens per day. **Details**: tokens, cost and time per project, role (hover a role for what it is), model and skill, plus skill drafting and memory updates, for today, 7 days, this month or all time. |
| **Performance** | Cost, latency, speed, cache use and call success of every model, an estimate of what routing saved, per project: **Charts**, or **Details** with the tables. |
| **Budgets** | Monthly limits per project (Block or Warn) and the cost warnings. |
| **Projects** | Cost, budget, chats and memory per project; make one active, create, archive; restore or permanently delete archived projects. |
| **History** | Every stored chat with filters (project, period, active or archived, title search) and sortable columns; open one to continue it. The project filter also has **Workspace (no project)** and deleted projects whose chats were kept. It loads the newest 5000 chats; filter to see older ones. |
| **Models** | Add models, keys, prices, thinking level, test, cooldowns. |
| **Routing** | The Conductor, Simple and Complex models. |
| **Project** | Every setting of one project in one place: autonomy, budget, models, planning, memory, execution, skills, GitHub and its folder. |
| **Memory** | Personal, professional and project memory; automatic updates and their history. |
| **Skills** | When skills run (Off, Manual only, Auto allowed), each skill's mode, editing, removing, usage and drafting cost. |
| **Execution** | Autonomy levels, the sandbox, what commands see and their limits, the step limits. |
| **GitHub** | The GitHub CLI, the GitHub token (check, replace, remove) and who commits. |
| **Scope** | The Workspace folder. |
| **Backups** | Snapshots of everything, your data or your projects, kept on this machine: take one, see what goes in, delete, and the space limit. |
| **System** | The security checklist, versions, where files are kept, sign-in (password, two-step codes, signed-in browsers), the access token, database and backups, models in cooldown. |
| **Guide** | This guide. |

Every page has **?** marks: hover one for an explanation, click to keep it open. A folder, a file path, an address or a command you may want elsewhere has a small copy symbol after it: click it and it turns into a green tick for a moment. Each section has its own address (for example `#/dashboard/usage`), so the browser's back button and bookmarks work. **Esc** or **← Back to chat** returns to the chat, which keeps running in the background.

## Settings reference

| Setting | Where | Default | Effect |
|---|---|---|---|
| Workspace folder | Scope | (none) | The folder that holds your projects; each folder inside is a project. |
| Conductor / Simple / Complex | Routing | (none) | Which model does what. Conductor can be *Off*. |
| Scout before Complex | Routing | On | The Simple model reads the project and writes a brief before a new Complex task. |
| Thinking per model | Models | Default | Reasoning effort: Default, Minimal, Low, Medium, High. |
| Prices per model | Models | LiteLLM list | USD per million input, output, cached-input tokens. |
| Autonomy | Execution (default and per project) | Supervised | What runs without asking: Supervised, Checkpointed or Autonomous; the hard limits always ask. |
| Project settings | Project (per project) | Follow global | A project's own plan mode, scout, memory updates, idle minutes, steps per turn, command timeout and network. |
| Sandbox | Execution | Off | Run commands in bubblewrap: only the working folder can change. Forced on by `OPTIMUX_REQUIRE_SANDBOX=1`. |
| Sandbox: network | Execution | On (off on a server) | Allow network access inside the sandbox. |
| Sandbox: extra read-only folders | Execution | (none) | Folders outside the project that commands may read. |
| Extra variables for commands | Execution | (none) | Variable names passed on to commands, besides the basic ones. |
| Command limits | Execution | Memory 0, file 1024 MB, processes 0 | Per-command limits; 0 = none. |
| GitHub token | GitHub | (none) | Lets new projects get a GitHub repository; checked with GitHub before it's saved. |
| Commit name and email | GitHub | (git's own) | Who the first commit of a new project, and approved model commits, are from. |
| Snapshot space limit | Backups | 5 GB | The most space snapshots may use. Automatic snapshots are removed first to make room; yours never. |
| Two-step codes | System → Sign-in | Off | Ask for a 6-digit code from an authenticator app when signing in. |
| Steps per turn: Simple | Execution | 8 | Model calls before **No steps left** asks what to do. |
| Steps per turn: Complex | Execution | 25 | Model calls before **No steps left** asks what to do. |
| Update project memory automatically | Memory → Project | On | Curate memory when a chat ends. |
| Idle minutes | Memory → Project | 10 | Update memory after this long without activity in a chat. |
| Skills | Skills | Auto allowed | Off, Manual only, or Auto allowed. |
| Skill mode | Skills (per skill) | Manual | Manual (`/name` only) or Auto (listed in prompts). |
| Monthly budget | Budgets (per project) | None | USD per calendar month, Block or Warn at 100%. |
| Warn before "Update memory now" | Budgets | On | Show the estimate and ask first. |
| Warn before "Escalate ↑" | Budgets | On | Show the estimate and ask first. |

## The terminal client

`optimux-tui` is Optimux in a terminal: the chat, the whole Dashboard, the Studio, and panes and tabs (as in tmux or Herdr) with chats, the Dashboard and shells side by side. It is only a client: the server runs everything, as for the web page, and both can be open at once.

### Installing it

It is a separate package from the server. On the computer you work from:

```bash
curl -fsSL https://raw.githubusercontent.com/optiware-ai/optimux/main/install-tui.sh | bash
```

It downloads the ready-made build for your computer (Linux or macOS, x86_64 or ARM) from the GitHub release, checks its SHA-256 checksum, and puts `optimux-tui` in `~/.local/bin`; nothing needs sudo. When there is no ready-made build for your computer (another system, or a Linux older than Ubuntu 22.04 or Debian 12), it builds it from the source with Rust, asking first if Rust has to be installed (with rustup, for you only).

**Options:** `--dir PATH` (another folder), `--version v0.8.0` (another release), `--from-source` (always build it here), `--server ADDRESS` (sign in at the end), `--yes`, `--uninstall`. `bash install-tui.sh --help` lists them. Run it again to update.

> **Prefer to read it first?** `curl -fsSL https://raw.githubusercontent.com/optiware-ai/optimux/main/install-tui.sh -o install-tui.sh`, read it, then `bash install-tui.sh`.

### Signing in

```bash
optimux-tui login --server 127.0.0.1:8000             # Optimux on this computer
optimux-tui login --server https://optimux.example.com # a server with a domain
optimux-tui                                           # the chat
```

It asks for your Optimux password (and the two-step code, when it is on). The session is kept in `~/.config/optimux-tui`, readable only by you; `optimux-tui logout` ends it on the server and forgets it here. Plain `http` to another computer is refused (the password would travel unencrypted): use HTTPS, or an SSH tunnel and `127.0.0.1`. `optimux-tui status` shows the server, whether you are signed in, and its version.

### The chat, the Dashboard and the Studio

The chat works as in the web page: Enter sends, Esc stops a request, Ctrl+N starts a new chat, Ctrl+O opens another, Ctrl+P switches project, and question cards (commands to approve, file changes, plans) are answered with y, n or a. **Ctrl+G** opens the **Dashboard**: every section of the web page (but Team), with a menu on the left; each section shows its keys in cyan under what it shows, and they are clickable. The **Studio** (first in the menu) shows the active project's files: edit a file in your own editor, send lines of it to the chat, and the Git pane (add, diff, commit, push). Charts and the Studio's preview stay in the web page.

### Panes and tabs

**Ctrl+b**, then a key: `v` splits right, `-` splits down, `h j k l` (or the arrows) move between panes, `z` zooms one, `x` closes one, `c` opens a new tab, `n`/`p` and `1`–`9` change tab, `t` (or `T`) names a tab, `r` resizes (or drag a border with the mouse), `q` quits everything. **Ctrl+b ?** opens the keys window: every shortcut, grouped, with a search; a click on one does it.

A new pane asks what it shows: a chat, the Dashboard, or a **shell** (your shell, in the active project's folder when that folder is on this computer). **Ctrl+b o** flips a pane between its shell and a chat; the other keeps running behind it. Tabs are at the bottom right; one turns yellow with **!** when a question waits in it. The layout comes back at the next start (shells start again, fresh, in their folder).

### Commands for scripts

Every section also has commands, for scripts and quick checks: `optimux-tui models list`, `optimux-tui usage`, `optimux-tui projects switch demo`, `optimux-tui studio changes`, `optimux-tui backups snapshots take`… `optimux-tui --help` lists them, and `--help` after any of them explains it. Anything that changes something asks first, or needs `--yes` when no one is at the terminal.

### Updating and removing

Run the installer again to update. `bash install-tui.sh --uninstall` removes the command; your sign-in and layout stay in `~/.config/optimux-tui` until you delete that folder (sign out first to end the session on the server).

## Keyboard and commands

| Key or command | Action |
|---|---|
| **Enter** | Send. In the `/` list: pick the highlighted item. |
| **Shift+Enter** | New line. In a list line (`1.`, `-`): the next item; on an empty item: end the list. |
| **Esc** | Close a dialog or the code viewer, leave the Dashboard, or stop the running request (in that order). |
| **/** | Show commands and skills; **↑ ↓** to move, **Tab** or **Enter** to pick. |
| `/new` | New chat. |
| `/simple`, `/complex` | Pin the tier for this chat (optionally followed by a request). |
| `/<skill>`, `/skill <name>` | Run a skill (optionally followed by a request). |

## Where your data lives

Everything Optimux keeps is in one folder, `~/.optimux` (set `OPTIMUX_HOME` to move it). Your projects are never used for this.

```
~/.optimux/
├── secrets.env                   API keys and the access token (mode 600: readable only by you)
├── auth.json                     your password's hash and the two-step secret (mode 600)
├── config/
│   ├── settings.json             Workspace folder, approvals, sandbox, memory, skills…
│   ├── models.json               your models, prices and thinking levels
│   ├── routing.json              which model is Conductor, Simple and Complex
│   ├── budgets.json              monthly budget per project
│   └── autonomy.json             autonomy level, default and per project
├── data/
│   └── optimux.db                SQLite: chats, every model call and its cost, task records (one per request, no text), failed calls and escalations, memory history, sign-ins
├── backups/
│   ├── optimux-2026-10-07.db     one copy of the database per day…
│   ├── optimux-2026-10-08.db     …the newest 14 are kept, each checked before it replaces anything
│   ├── last-check.json           the result of the last check (shown in Dashboard → System)
│   └── failed/                   a copy that failed its check, kept aside (only if it ever happens)
├── snapshots/                    snapshots taken in Dashboard → Backups
│   ├── 2026-10-14_093000-data.tar.gz
│   └── 2026-10-14_093000-data.json   what the snapshot holds (for the list)
├── memory/
│   ├── personal.md               about you
│   ├── professional.md           your coding style and rules
│   └── projects/
│       ├── notes-api.md          one file per project (kept up to date automatically)
│       └── website.md
├── skills/                       global skills, available in every project
│   ├── run-tests/
│   │   └── SKILL.md
│   └── commit-message/
│       └── SKILL.md
├── logs/
│   └── migrations.log            files moved into this layout from older versions
└── legacy/                       old files and removed skills: moved here, never deleted
    └── skills/
        └── global-old-skill-20261008-101500/
```

Inside your Workspace folder, Optimux only ever adds what you ask for:

```
~/git/                            the Workspace folder
├── notes-api/                    a project (your files)
│   └── .optimux-skills/          optional: skills for this project only
│       └── release-notes/
│           └── SKILL.md
├── website/
└── .archive/                     projects you archived (moved here, never deleted)
```

- **Chats and costs are never cleared**: not by a restart, a new chat, or an update. Deleting a chat removes the conversation; its cost records stay in Usage.
- A database **backup** is made each time the server starts (one per day, 14 kept).
- **Dashboard → System** shows all these paths, the database size and the latest backup.
- `~/.optimux` is readable only by you (mode 700), and `secrets.env` and `auth.json` by nobody but you (mode 600); Optimux sets this on every start.

### Snapshots

A **snapshot** is a copy kept on this machine, so you can try something and go back. Open **Dashboard → Backups** and choose what to save:

- **Everything** (the default, recommended) holds your data and all your projects, in one snapshot taken at the same moment. Use it before an experiment, so you can go back fully.
- **Data only** holds your settings, models and routing, memory, skills, the database (chats, usage and costs, memory history, sign-ins) and your keys (`secrets.env`, `auth.json`). It leaves out the daily backups, the snapshots themselves, logs and `legacy/`.
- **Workspace only** holds your projects (all of them, or the ones you tick), each with its project memory file. Folders that can be rebuilt (`node_modules`, `.venv`, `venv`, `__pycache__` and tool caches) are skipped unless you untick the box. Archived projects are not included, a project folder that is a link to another folder is not followed, and Optimux's own data folder (with your keys) is never copied into a project, even when a project contains it.

Choosing Data only or Workspace only shows a yellow note saying what will **not** be saved. **Take snapshot** then asks first, naming what is left out (including projects you didn't tick): **Take Everything instead**, **Proceed with only my data** / **only the selected projects**, or **Cancel**.

**Show what goes in** lists every part with its size, what is skipped and what is left out, and says whether it fits. **Take snapshot** runs in the background; the list shows *taking…* until it is ready. Add a note (for example "before trying the new routing") so you know later why you took it.

Each row names its projects (or counts them when there are more than three); **Details** shows the projects, every part with its size, what was skipped or left out, the file's full path (with **Copy**), the Optimux version that took it, and **Read the README**, which shows `BACKUP-README.md` from inside the file, formatted, without unpacking it; each command has a **Copy** button. The version is the release and the exact commit, such as `v0.4.0 (5e0673b)` (`-dirty` means the Optimux code had uncommitted changes). **Delete** asks inside the row before removing the file, and a message confirms it. The folder is shown above the list, with **Copy** and a **?** explaining the files.

Each snapshot is one `.tar.gz` file in `~/.optimux/snapshots/`, readable only by you (on a server installed with the installer, that is the `optimux` user, so use `sudo`). Inside, `BACKUP-README.md` (Markdown, easy to read in a terminal too) explains the contents and how to restore by hand, `manifest.json` describes it for Optimux, and `SHA256SUMS` holds a checksum of every file (after unpacking, `sha256sum -c SHA256SUMS` checks them).

A file that changes while it is copied (a log, a database in use) is stored as it was when the copy began, and a file that can't be read is left out; the list shows a **warning** badge for both (hover it for the files). Databases inside your projects are copied as plain files: if one was in use, check it after a restore.

**Space.** Sizes are counted before compression, so the archive is usually smaller. Snapshots may use up to the limit set in Backups (5 GB by default), and never the last 200 MB of free disk. To make room, Optimux removes its own **automatic** snapshots, oldest first. Yours are never removed automatically: delete them yourself when you no longer need them.

A snapshot lives on the same disk as the data, so it doesn't protect you against losing the disk. Keep a copy elsewhere too: download it.

### Daily backups of the database

Besides snapshots, Optimux copies its **database** every time it starts (one file per day, in `backups/`): your chats, usage and costs, memory history and sign-ins. Settings, keys, memory files and projects are not in them; snapshots cover those. **Dashboard → Backups → Daily backups of the database** lists them, newest first:

- **✓ checked**: the copy passed SQLite's check when it was made. Copies made before v0.5.2 show **not checked: check now**.
- **Back up now** takes today's copy right away (checked, like the one at start). **Keep the newest** sets how many are kept, from 3 to 60 (14 by default); the oldest go at the next backup.
- **Restore…** merges that day's database with your current one: chats and plans you no longer have come back, and the history of both is kept (see **Merged, never rolled back** below). As with a snapshot, you type the confirmation, your current data is saved in a Data snapshot first, and the merge happens when Optimux restarts.
- **Download…** gives an encrypted copy (a one-time key or your public key, as for snapshots): it holds your chats, so it never leaves the server unencrypted. `age -d` turns it into an SQLite file.
- **Delete** removes one, after asking in the row.

### Downloading a snapshot

In a snapshot's **Details**, **Download this snapshot…** prepares a copy to keep on your computer or another disk. A snapshot with your keys (Data, Everything) only leaves the server **encrypted**, with [age](https://age-encryption.org):

- **Encrypt with a one-time key** (recommended): Optimux makes a key and shows it **once**. Copy it or **Save the key as a file**, tick **I have saved the key**, then download. Optimux doesn't keep the key: without it, nobody can open the file, and neither can you if you lose it. Keep the key apart from the file, for example in a password manager.
- **Encrypt to my public key**: paste an `age1…` key or your SSH public key (`ssh-ed25519 …` or `ssh-rsa …`); only your secret key opens it. **Remember this public key** saves it for next time. **How do I get a public key?** in the panel walks you through it:
    1. Use a key from **the computer where you will open the download**, never one made on the server (the secret half must not live next to the backup).
    2. Most developers already have one: on your computer, `cat ~/.ssh/id_ed25519.pub` (or `id_rsa.pub`; on Windows, `type $env:USERPROFILE\.ssh\id_ed25519.pub`).
    3. None yet: `ssh-keygen -t ed25519`, or a key just for backups with `age-keygen -o ~/optimux-backup.key` (it prints `Public key: age1…`).
    4. Paste only the public part: the `.pub` line or the `age1…` key, never the secret file. Hardware-token keys (`sk-ssh-…`) don't work with age.
- **No encryption**: only for a Workspace snapshot, which holds no keys.

The download link works for one hour. To open the file on your computer, install age (`apt install age`, `brew install age`) and run the command shown, for example:

```bash
age -d -i optimux-key-2026-10-15_093000-full.txt -o snapshot.tar.gz optimux-snapshot-2026-10-15_093000-full.tar.gz.age
mkdir -m 700 restore && tar -xzf snapshot.tar.gz -C restore
```

### Restoring a snapshot

In the list, **Restore…** on a snapshot opens a panel that lists its parts. Tick what to put back:

- **Settings, memory, skills** and the **database** (chats, memory history, the list of deleted projects) are ticked by default.
- **API keys** (`secrets.env`) and **password and two-step codes** (`auth.json`) are **not** ticked by default: an older copy would bring back keys or a password you may have changed since. Tick them on a new server, or if you lost them.
- **Each project** is ticked. A project that exists now moves to **Archived projects** first (you can bring it back from there); a project that no longer exists comes back as new. Its project memory comes with it, and the change is recorded in the memory history (so **Undo** works).

Then type **yes I am sure I want to restore the backup** and click **Restore**. What happens:

1. Every file in the snapshot is checked against its checksum (`SHA256SUMS`), and its structure is checked (no paths that leave the folder, nothing written through a link). If anything doesn't match, **nothing is restored**.
2. When you restore data, your **current data is saved first** in a new Data snapshot ("Before restoring …"). It is yours: it is never removed automatically.
3. **Projects are put back at once.**
4. **Data is put back when Optimux restarts.** A yellow box at the top of Backups says so. Click **Restart now** when it is offered: Optimux restarts itself and the page reloads. It is offered when Optimux runs as a service set up by the installer (after `optimux update`, older installs get it too). Otherwise run `optimux restart` (`sudo optimux restart` on a server). While the restore waits, other changes (settings, memory, models) wait too, since the restart would replace them. Until then, chat replies wait, so no new chat is lost by the restore. **Cancel the restore** drops it without changing anything.
5. After the restart, a green box says what was put back and where the files it replaced are: `~/.optimux/legacy/before-restore-<time>/`. **Nothing is deleted.**

Links (shortcuts) inside your projects come back as links. In Optimux's own data a link could point your keys or database somewhere else, so links there are never restored (the result says how many were left out).

**Merged, never rolled back.** A restored database is merged with your current one, so you can move work between two computers with backups and lose nothing on either side:

- **History from both sides, each row once:** usage and costs, task records (with working time), failed calls and escalations, memory history (in time order) and the list of deleted projects.
- **Chats and plans from both sides.** One that is on both keeps its **more recently updated** copy, with its messages. A task's rating keeps the most recent one.
- **Your current sign-ins** stay (a sign-out you did is not undone).

So a restore brings back what is missing, but it doesn't turn a chat back to an older state. To see an old state, open the Data snapshot or daily backup elsewhere.

A restore is refused while a reply is running, while a snapshot is being taken, or while another restore waits for the restart.

**From a downloaded file.** **Restore from a downloaded file** (under the list) takes a snapshot you downloaded earlier, from this server or another one: this is how you move Optimux to a new machine.

1. Choose the file (`….tar.gz.age` or `….tar.gz`) and click **Upload and check**.
2. If it is encrypted with a one-time key, paste the key (`AGE-SECRET-KEY-1…`) or **Choose the key file** (`optimux-key-….txt`), then **Decrypt and check**. The key is used once and kept nowhere. A wrong key can be corrected without uploading again.
3. The whole file is checked; it then appears in the list as **Uploaded: …**, with the restore panel open.

If you encrypted the download to your **SSH key**, don't paste your private SSH key into a web page: open the file on your computer first (`age -d -i ~/.ssh/id_ed25519 -o snapshot.tar.gz <file>.age`) and upload the `.tar.gz`.

### Backing up, starting over, moving

**Back up** by copying the whole folder while the server is stopped, or just `~/.optimux/backups/` (a daily copy of the database) to another disk from time to time. The backups live in the same folder, so they don't protect you against deleting it.

**Every daily backup is checked** (SQLite's `quick_check`) before it replaces anything. Dashboard → System shows **✓ checked** next to the latest backup. If a new copy fails, it is kept aside in `backups/failed/`, today's earlier backup and all older ones are kept (nothing is pruned), the log says so at start, and Dashboard → System shows a red warning. A failed check usually means the database itself is damaged (a bad disk, a full disk during a write): take a snapshot of what's there, stop Optimux, and copy the newest good backup over `data/optimux.db` (keep the damaged file aside), then start again.

**Starting over.** If `~/.optimux` disappears, the next start rebuilds the structure: a **new access token** (printed in the terminal; the sign-in page asks for it to set a new password), an empty database, default personal and professional memory, the starter skills and the example models. **Everything else is gone for good**: API keys, chats, usage and cost history, memory and its history, your skills, models, routing, budgets and settings. Your projects and their `.optimux-skills/` are untouched. To start fresh without losing anything, **rename** the folder instead of deleting it:

```bash
mv ~/.optimux ~/.optimux.old      # Optimux starts clean; put it back to undo
```

If the folder is deleted while the server is running, Optimux keeps working with a fresh, empty database; restart it to also get a new token and the starter files.

**Moving to another machine.** The easiest way: take an **Everything** snapshot, download it encrypted, install Optimux on the new machine, and restore the file there (see *Restoring a snapshot*; tick the keys and the password too). By hand: stop the server, copy `~/.optimux` (it contains your keys: use a secure channel, e.g. `scp` or an encrypted drive), and start Optimux there. Update the Workspace folder in **Scope** if your projects live elsewhere.

## Running on a server

Optimux can run on a VPS so you can use it from anywhere. A server is reachable by everyone on the internet, so it needs more than a password. The `deploy/` folder in the repository has the files used below; **Dashboard → System → Security checklist** shows what is in place.

### What server mode changes

Start Optimux with `OPTIMUX_SERVER=1` and:

- the **sandbox is required** (if bubblewrap doesn't work, commands are refused);
- the **autonomy levels** apply only while the sandbox works; otherwise every command and file change waits for you;
- commands have **no network** unless you turn it on in **Execution → Sandbox**. When a command fails because of it (*Could not resolve host*, *Temporary failure in name resolution*, *Network is unreachable*…), Optimux adds a line saying so, in the chat and for the model, so the model tells you instead of retrying;
- the sign-in cookie is only ever sent over **HTTPS**.

### With the installer

On the server (as root, or a user with `sudo`):

```bash
curl -fsSL https://raw.githubusercontent.com/optiware-ai/optimux/main/install.sh | bash
```

Choose **A server (VPS)**. The installer then:

1. asks for your **domain name** (and checks it points at the server), or sets up **SSH-tunnel-only** access if you have none;
2. installs Python, git, bubblewrap, **Caddy** (HTTPS) and ufw;
3. creates the **optimux** user, puts the program in `/opt/optimux` (owned by root, read-only for the service) and the data in `/var/lib/optimux`;
4. writes `/etc/optimux/optimux.env` with **server mode** on, and asks for your **password**, a first **API key**, **GitHub** (installs `gh`, checks a token), and checks the **sandbox** (applying the AppArmor fix on Ubuntu 23.10+ if needed);
5. installs the hardened **systemd service** and gives Caddy its own file, `/etc/caddy/optimux.caddyfile`, imported from the main Caddyfile, so **other sites on the server keep working** (if the Caddyfile is still the package's example, it is replaced and kept as `Caddyfile.before-optimux`); the configuration is validated before Caddy restarts, and put back if Caddy rejects it;
6. offers the **firewall**: ufw (SSH stays open on the port it really uses; it won't turn the firewall on unattended if it can't tell which port that is). Before that it lists the **other services listening on public ports** (another website, a VPN, ...), which the firewall would block, and asks: keep them reachable, leave the firewall off, or block them. Unattended (`--yes`), it leaves the firewall off when it finds any, and prints the command to turn it on. On Fedora it opens 80/443 in **firewalld** instead; and **automatic security updates** on Debian/Ubuntu;
7. starts everything and waits for the HTTPS certificate.

Unattended: `... | sudo bash -s -- --server --domain optimux.example.com --yes` (then set the password with `sudo optimux password`).

#### Without a domain: the SSH tunnel

With **SSH tunnel only**, Optimux listens only inside the server (`127.0.0.1:8000`); nothing on the internet can reach it, not even you directly. You reach it through your normal SSH login, with a tunnel that **you run on your own computer**, not on the server:

```bash
ssh -N -o ExitOnForwardFailure=yes -L 8000:127.0.0.1:8000 you@your-server-address
```

Then open **http://localhost:8000** in your browser. Keep that terminal open: the tunnel lasts as long as the SSH connection.

- Use the login and address you normally use for SSH (`root@203.0.113.7`, for example). The installer's final summary prints the exact command, and `sudo optimux open` or `sudo optimux status` on the server prints it again.
- `-L 8000:127.0.0.1:8000` means "port 8000 **on my computer** → port 8000 **inside the server**". The two numbers don't have to be the same.
- **Port 8000 busy on your computer?** Optimux can't see your computer, so it can't check this for you. The command includes `-o ExitOnForwardFailure=yes`, so ssh stops right away with *"Address already in use"* or *"cannot listen to port"* instead of staying connected without a tunnel. Then:
  - get the command with another port on your side: `sudo optimux open --local-port 9000`, and open http://localhost:9000;
  - or keep that choice for every printed command: `sudo optimux port --local 9000` (`--local same` goes back);
  - to see what uses the port on your computer: `lsof -nP -iTCP:8000 -sTCP:LISTEN` (Linux, macOS), or `netstat -ano | findstr :8000` (Windows).
- **Port 8000 needed by something else on the server?** `sudo optimux port 8100` moves Optimux: it checks that 8100 is free (and names the program if it isn't), updates the service, restarts, checks that Optimux answers (and goes back to the old port if it doesn't), and prints the new tunnel command. Your old tunnel stops working. `optimux update` keeps the port. No firewall change is needed: Optimux only listens inside the server. With a domain, Optimux uses a socket behind Caddy, not a port, so there's nothing to move.
- **Shorter every day:** `sudo optimux open --ssh-config` prints a block for `~/.ssh/config` on your computer; the tunnel is then just `ssh -N optimux`. `--background` gives a command that runs in the background (`ssh -f`) and keeps the connection alive. `--user` and `--host` put your own login and address (or SSH alias) in the command.
- `-N` opens only the tunnel, without a shell. Add `-p 2222` if your SSH server listens on another port.
- On Windows, the same command works in PowerShell (OpenSSH is built in).
- **Behind NAT, an office network or in a container**, the address the installer finds (the one the server uses to reach the internet) may belong to the router or gateway, not to the server; the installer then adds a note with the server's own address. Use whichever address your computer can reach. On cloud servers (AWS, Google Cloud, ...) the public address is the right one.
- **No SSH server on the machine** (common in containers): the installer says so instead of printing a command that can't work. Install one (`sudo apt install openssh-server`), or, in an Incus container, forward the port from the host: `incus config device add <container> web proxy listen=tcp:127.0.0.1:8000 connect=tcp:127.0.0.1:8000`.

Uninstalling (`sudo optimux uninstall`) removes the program, the service, Optimux's Caddy file and its import line (other sites stay), and asks separately before deleting `/var/lib/optimux` and the optimux user. Firewall rules for 80/443 are left in place.

> On Fedora and RHEL, `sudo` doesn't search `/usr/local/bin`: use `sudo /usr/local/bin/optimux`. With SELinux enforcing, Caddy may need permission to connect to Optimux's socket; this hasn't been tested yet.

The steps below do the same by hand.

### Step by step (Debian or Ubuntu)

These steps assume a fresh server, a DNS name (here `optimux.example.com`) pointing at it, and SSH access as a user with `sudo`. Keep your SSH session open until the end.

1. **Packages and firewall.**
   ```bash
   sudo apt update && sudo apt install -y python3-venv git bubblewrap caddy ufw
   sudo ufw allow OpenSSH && sudo ufw allow 80,443/tcp && sudo ufw enable
   ```
   (On older releases, install Caddy from caddyserver.com's apt repository.) If the server already runs other services, check first with `sudo ss -tulpn` and add a `sudo ufw allow <port>/<tcp|udp>` rule for each one that must stay reachable, or the firewall will block it.
2. **A user just for Optimux** (no login, no sudo):
   ```bash
   sudo useradd --system --create-home --home-dir /var/lib/optimux --shell /usr/sbin/nologin optimux
   sudo -u optimux mkdir -p /var/lib/optimux/workspace
   ```
3. **The code**, owned by root so the service can't change it:
   ```bash
   sudo git clone https://github.com/optiware-ai/optimux.git /opt/optimux
   sudo python3 -m venv /opt/optimux/.venv
   sudo /opt/optimux/.venv/bin/pip install -r /opt/optimux/requirements.txt
   ```
4. **Settings and service:**
   ```bash
   sudo install -d -m 750 -g optimux /etc/optimux
   sudo install -m 640 -g optimux /opt/optimux/deploy/optimux.env.example /etc/optimux/optimux.env
   sudo cp /opt/optimux/deploy/optimux.service /etc/systemd/system/
   sudo systemctl daemon-reload && sudo systemctl enable --now optimux
   sudo journalctl -u optimux -n 30     # the access token is printed here on the first start
   ```
5. **HTTPS.** Let Caddy reach Optimux's socket, put your DNS name in `/opt/optimux/deploy/Caddyfile`, and install it:
   ```bash
   sudo usermod -aG optimux caddy
   sudo cp /opt/optimux/deploy/Caddyfile /etc/caddy/Caddyfile    # then edit the name in it
   sudo systemctl restart caddy
   ```
   Caddy gets the certificate by itself.
6. **Sign in** at `https://optimux.example.com`: paste the token, choose a password, then turn on **two-step codes** in **Dashboard → System → Sign-in**.
7. **Check the sandbox** in **Dashboard → Execution**. On Ubuntu 23.10 and later, if it says bubblewrap "can't create a sandbox here", AppArmor is blocking it: copy `deploy/apparmor-bwrap` to `/etc/apparmor.d/bwrap`, run `sudo apparmor_parser -r /etc/apparmor.d/bwrap`, then **check again**. (This lets every local user use bubblewrap, which is fine on a server that only runs Optimux.)
8. **Set the Workspace folder** to `/var/lib/optimux/workspace` in **Dashboard → Scope**, and add your models.

> **There is no port to open.** Optimux listens on a Unix socket (`/run/optimux/optimux.sock`) that only Caddy can open, and commands run by the model can't see it; Caddy is the only way in. The service unit also keeps the system read-only for Optimux (except `/var/lib/optimux`), caps the memory, processes and CPU of Optimux and its commands together, and gives it no way to gain privileges.

**Updating:** `sudo optimux update` (installed with the installer), or by hand: `cd /opt/optimux && sudo git pull && sudo /opt/optimux/.venv/bin/pip install -r requirements.txt && sudo systemctl restart optimux`.

A tab that was open during an update shows **Optimux was updated** at the top when it reconnects: it still runs the old page, so new features may be missing or behave oddly. Click **Reload** (after a running reply has finished); the chat stays as it is. **Later** hides it until the next update.

**Backups:** copy `/var/lib/optimux/.optimux` (it holds your keys: keep the copy encrypted) and your Workspace off the server.

**Local models** (Ollama) are usually too slow on a small VPS; use hosted models, or a cheap hosted model as the Conductor.

## Several people on one server

Two ways, for two situations:

| | **Separate copies** (`--name`) | **Team mode** (the team add-on) |
|---|---|---|
| For | People who work **independently** and just share a VPS | People who work **with you**, on your projects |
| Sign-in, keys, models | Each has their own; nobody sees the others' | Your models and keys; members sign in with their own password |
| Budget | Each pays for and watches their own | You give each member a monthly amount |
| Dashboard | Each has the whole Dashboard of their copy | Members get a chat page; the Dashboard stays yours |
| Projects | Each has their own Workspace | You choose who works on which project |
| Cost | Free, part of this repository | A separate commercial add-on (see *Running Optimux for other people*) |

### Separate copies on one server

Each copy is a complete Optimux of its own: its own system user (`optimux-anna`, no login, no sudo), its own service, program folder (`/opt/optimux-anna`), data and Workspace (`/var/lib/optimux-anna`), keys, password and web address. The same server hardening as the first install keeps the copies apart: each service can write only in its own folder, and the sandbox gives each command only its own project.

**Adding one.** Run the installer again on the server and choose **Install another copy, for someone else on this server**, then give it a short name; or, for scripts:

```bash
bash install.sh --server --name anna --domain anna.example.com
```

`anna` becomes `optimux-anna` (letters and digits; dashes between them). With a domain, point it at this server first, as for the first install: each copy gets its own HTTPS site in Caddy. Without one, the copy listens on the next free port on 127.0.0.1 and is reached through an SSH tunnel, as usual; `sudo optimux-anna open` prints the command. Choose the password when the installer asks, or give the person the access token (`sudo optimux-anna token`) so they choose it themselves at the first visit.

**Managing it.** Each copy has its own command with its name: `sudo optimux-anna status`, `update`, `logs`, `password`, `uninstall` and the rest. `optimux list` shows every copy, and `optimux --name anna <command>` works too. Updating one copy doesn't update the others; to update them all: `for n in $(optimux list --names); do sudo "$n" update; done`.

**Good to know:**
- **Memory and CPU.** Each copy is a full Optimux, with the limits of its service (3 GB of memory and two CPUs by default). On a small VPS, lower them per copy: `sudo systemctl edit optimux-anna`, then `[Service]` and `MemoryMax=1G`.
- **Uninstalling one copy** leaves the others as they are: their web addresses in Caddy and the AppArmor rule the sandbox needs stay.
- **The person doesn't need an account on the server** to use their copy: the web page is enough. Only someone who manages the copy (update, password) needs `sudo`.
- **Install one copy per person, not per project:** projects are folders inside a copy's Workspace.

## Running Optimux for other people

> This part needs the **team add-on**, a separate commercial product. Without it `optimux enable-team` says so and Optimux stays a tool for one person; everything else in this guide works as described.

Optimux starts as a tool for one person. `optimux enable-team` turns your password into the **first admin's**; from then on you can invite members. Members get a slim chat page of their own (see *The members' page* below); the rest of the Dashboard stays with the admin for now. The admin finds the people, the invitations and the access log in **Dashboard → Team** (the entry appears once team mode is on); the page refreshes itself every few seconds while it is open. Turning it back off (`optimux disable-team`) signs the members out and keeps their data.

- **The sandbox is required.** Team mode turns it on and `optimux enable-team` refuses where bubblewrap does not work. In team mode a command can see only its own project, never the other projects in the Workspace.
- **Two doors.** Members sign in with their name and password. You sign in through the admin door with the admin password (and two-step code, if on). The members' door never opens an admin account.
- **Invitations only.** There is no open sign-up. An invitation is a link that works once, for 7 days; Optimux shows it once and keeps only a fingerprint of it. Inviting again replaces the link and the old password. Optimux doesn't send email: **Dashboard → Team → Invite** writes the message for you to copy into your own email or chat. The link carries its secret after a `#`, which browsers never send to the server. Members open it, read what they agree to, choose, and set their password. The admin's own sign-in is at `/login?admin=1` (the *Admin sign-in* link on the members' page). A browser that is already signed in is sent straight to the app; a browser signed in as a member is shown the admin form instead. A browser holds one sign-in at a time, so use separate browsers or private windows to be admin and member side by side.
- **What the admin can see.** Always: when each member used which model, the cost and the counts. Reading a member's chats and what was sent to the models needs that member's *yes*, given when they activate the account and revocable at any time. What was sent includes the memory text; project memory is shared by the project's members and is updated from the chats held in it. The member sees all this in the text they agree to.
- **How this looks in the lists.** In Dashboard → History there is a *Member* menu (Everyone, you, or one member) and a Member column; the same menu is in Usage → Details. Every row says whose it is. For a member who has not agreed, the row shows 🔒 Private chat or Private request with numbers and models only, with nothing to open, and a search never looks inside. You cannot rename, archive or delete a member's chats from here. Opening a member's chat or what was sent is refused for them; for a member who agreed it opens, and one line goes into the log. A member's chat opens to read only, never to continue. Looking at a named member's usage is logged too; the plain totals are not. A disabled member counts as not agreed.
- **The members' page.** A member who signs in lands on a chat page: a menu with only the projects the admin gave them, a New chat button, a menu of their own chats, the chat itself, and a box asking *Approve* or *Decline* (with an optional reason) before any command runs. Their chats are theirs: other members never see them, and the admin sees them only if the member agreed. The member can switch project between requests (not while one is working) and the page follows the admin's changes within a few seconds. **Account** is the page with the consent choice and the access log; a member whose account is disabled sees a notice and is signed out after a few seconds. **My notes** opens two boxes, one about the member (name, language, how they like answers) and one about their way of working. Each member has their own; they go with that member's requests only, never with another member's or the admin's, and no page or route lets another member or the admin open them. (If a member allowed the admin to read their chats, what was sent to the model includes these notes.) The assistant can add to them when the member asks it to remember something. Members cannot create, switch, archive or push projects; project notes are shared by the project's members and updated from their chats as usual.
- **What members may do without asking.** Members start strict: every command and file change waits for their own approval (the box on their page), and their commands run in the sandbox **without a network**, so downloads, installs and `git fetch` fail with a note telling them to ask you. In **Dashboard → Team → What members may do without asking** you loosen this per project: the same three levels as Execution (*Supervised*, *Checkpointed*, *Autonomous*) and a tick for the network. It is separate from your own level for the project, and a member's approval box never offers to change it. Whatever the level, pushes, deletions, installs and paths outside the project still ask, and members can never push to GitHub. The sandbox is always on in team mode, so a member's command can change only the project they are in.
- **Budgets for members.** In **Dashboard → Team → Monthly budget for each member** you give a member a monthly amount over all their projects together, and choose *Stop* or *Only warn* at the limit. A project's own budget (Dashboard → Budgets) counts everyone working in it, so a member can be stopped by either one. When it is used up and set to Stop, the member's next request is refused with a line saying to ask you, and a plan that is running pauses before the next model call; nothing is lost. Raise or remove the amount and they carry on. The member sees *Budget: $1.20 of $5.00 this month* on their page (yellow from 80%, red from 100%); they never see what others spend. Calls without a known price can't be counted, as with project budgets.
- **Passwords.** A member changes their own on their **Account** page (current password, then the new one twice, at least 12 characters). Their other browsers are signed out; the one they use stays. A wrong current password counts like a failed sign-in, so too many of them make the page wait. If a member forgets it, **New link** on the Team page gives them a new invitation (the old password stops working). **Last sign-in** on the Team page now shows the admin's too.
- **Disable, or Dismiss.** *Disable* is a pause: the member is signed out and can't sign in until you press *Enable*; their projects and budget stay as they were. *Dismiss* is for someone who has left: they are signed out, can't sign in (they are told their account was closed), are taken off every project, lose their budget and disappear from the Team lists (tick *Show dismissed members* to see them; *Restore* gives the account back, without projects or budget). Either way nothing is deleted: their chats, usage and history stay, and the name stays theirs. Chats of a disabled or dismissed member can't be read by you, whatever they agreed to before. Their name still shows, marked *dismissed*, in the Member menus of History and Usage.
- **What a member's chat can do (server side; their page comes next).** A member's chat connection works in one project at a time, chosen among the projects you put them on, and can be moved only to another of those. They see and open only their own chats. Their model gets the project's notes but not your personal and technical notes, and cannot create, switch or archive projects or push to GitHub (those use your sign-in). Only one request runs in a project at a time: a second one is told to wait.
- **Disabling someone.** Their open page shows "Your account has been disabled by the admin. Please contact your admin." and signs itself out a few seconds later. If they try to sign in with the right password they get the same message; a wrong password still gets the plain "Wrong name or password", so strangers can't find out which accounts exist or are disabled. Enabling the account again needs a fresh sign-in.
- **Choosing projects.** On the Team page, "Who works on which project" is a table of members and projects: tick the projects each member may use. A member's own page lists only their projects. Taking a project off a member, or archiving it, keeps the tick; it counts again when the project is back. (For now this only decides what members are shown; chatting in projects comes in the next steps.)
- **A log nobody can edit.** Every time an admin opens a member's data, one line is added (who, what kind, which item, when; never the content). The member can read their own lines; the database refuses to change or delete them.
- **Your responsibility.** You decide who to invite and what to tell them. Optimux is not legal advice: depending on your country and on who the members are (employees, for example), consent may not be enough on its own and the law may require more, such as an agreement with staff representatives. Also tell members that their requests are sent to the model providers you have set up.

## Security

- **Run on 127.0.0.1** unless you know you need more. (Locally, uvicorn believes the `X-Forwarded-For` header from 127.0.0.1, so other programs on the machine could hide which address they come from; add `--no-proxy-headers` if other people use the same machine. *Running on a server* avoids this with a socket only Caddy can open.) For remote access, use an SSH tunnel (`ssh -L 8000:127.0.0.1:8000 yourserver`) or *Running on a server*.
- **Sign-in.** Every page, API call and the live connection need a signed-in browser (password, plus a two-step code if you turned it on) or the access token. Wrong attempts are limited per address.
- **Other websites** open in your browser can't use your Optimux: the sign-in cookie is never sent with requests from other sites, and changes from other web origins are refused (add exceptions with `OPTIMUX_ALLOWED_ORIGINS` only if you really need them).
- **Unknown addresses are refused** (against *DNS rebinding*, where a website makes its own name point at your computer): Optimux answers only when opened as `localhost`, by an IP address (`127.0.0.1`, or a LAN address such as `192.168.1.20`), or by a name listed in `OPTIMUX_ALLOWED_HOSTS` (comma-separated). Any other name gets *400: Optimux doesn't answer for the address…*. The SSH tunnel (`localhost:PORT`) and a server installed with a domain (Caddy talks to Optimux over its socket, and answers only for your domain) need nothing. Only a setup of your own that reaches Optimux by name over TCP (for example a proxy to `127.0.0.1:8000`, or `http://mybox.lan:8000`) needs the name in `OPTIMUX_ALLOWED_HOSTS`.
- **Replies can't run code in the page.** Everything shown as formatted text (model replies, the guide, charts) is cleaned before it is displayed, and the page only runs Optimux's own scripts, all served by Optimux itself (no CDN). Browsers are told never to put Optimux inside another site's frame.
- **Turn on the sandbox.** Without it, approved commands run with all your permissions. With it, they can only change the working folder and can't see your home folder or Optimux's keys. On a server, use `OPTIMUX_SERVER=1` so it can't be turned off.
- **Keys never enter your repositories or command environments**, and memory updates are told never to store secrets.

## Troubleshooting

**The sign-in page asks for the access token.**
No password is set yet (first start, or `auth.json` was deleted). Copy the token from `~/.optimux/secrets.env` (the `OPTIMUX_TOKEN=` line) and choose a password.

**"Too many failed attempts" / "Too many wrong codes".**
Five wrong passwords or codes from one address lock it for 15 minutes; 30 wrong passwords from anywhere, or 10 wrong codes in an hour, pause password sign-in for everyone. Wait, or restart the server to clear the counts.

**"Wrong or already used code".**
Each two-step code works once. Right after turning codes on, wait for the next one (they change every 30 seconds). If codes are always refused, check the time on the phone and the server.

**Signed out right after signing in, on a server.**
The cookie is only sent over HTTPS in server mode. Open the `https://` address.

**The dot is red ("Offline, retrying…").**
The server isn't running or isn't reachable. Start it again; the page reconnects by itself and reopens your chat. A red bar at the top says for how long. If a request was running, it goes on on the server for up to 2 minutes and comes back to the page when the connection does.

**"Skipping … (cooldown)" or a model shows *cooldown*.**
The provider reported a quota limit or repeated errors. Optimux uses the other tier meanwhile. Check your provider account, then **Clear** the cooldown in System or click **Test** on the model.

**"Routing role 'simple_model' is not configured".**
Choose models in **Dashboard → Routing**.

**A request was refused or paused because of the budget.**
The project reached a **Block** budget. Click **Raise budget**, or switch the project to **Warn**.

**"Outside the project" on a command that looks harmless.**
The command mentions a path outside the active project (for example `cd ..` or an absolute path). Check it; approve it if you meant it. It asks at every autonomy level.

**"Also on GitHub" is greyed out, or the GitHub step failed.**
The reason is shown next to it. *gh isn't installed*: install it on the Optimux machine (or run `optimux github`). *GitHub isn't set up*: add a token in Dashboard → GitHub. *Resource not accessible* or *403* during the push: a fine-grained token needs **Administration** and **Contents** set to *Read and write* for **All repositories**. The project folder is kept either way; push it yourself later.

**"git doesn't know who commits".**
Set the commit name and email in Dashboard → GitHub (on a server, the Optimux user has no git settings), then make the first commit by hand.

**"Refused: the sandbox is on but unavailable".**
The sandbox is on, but bubblewrap is missing or can't create a sandbox (some systems disable unprivileged user namespaces). Install it (`sudo apt install bubblewrap`), then click **check again** in Execution → Sandbox. Commands are refused on purpose rather than run unprotected. Optimux checks this when it starts: a red notice above the chat box says so before you approve anything.

If the reason is **"Can't mount proc … Operation not permitted"**, something is mounted over parts of `/proc` where Optimux runs, and the kernel then refuses each command its own `/proc`. In a systemd service this comes from `ProtectHostname`, `ProtectProc`, `ProcSubset`, `ProtectKernelTunables` or `ProtectKernelLogs` (`ProtectHostname` only does it together with other settings, such as `ProtectSystem`). The service file Optimux installs sets none of them since v0.4; `sudo optimux update` installs the corrected file. To check a service by hand: `systemctl cat optimux | grep -E "^(Protect|Proc)"`. In a container (`systemd-detect-virt` says `lxc` or `openvz`), the host may mount files over `/proc`, and only the host can change that.

**With the sandbox on, a command can't find a file, a virtualenv or a library.**
Only the project folder, the system and the folders you list are visible. Keep the virtualenv inside the project, or add the folder under **Extra read-only folders**. Files written to `~` or `/tmp` disappear after each command.

**`git push` fails inside the sandbox.**
SSH keys are hidden from sandboxed commands. Use an HTTPS remote with a credential helper, or run the push yourself.

**A command was cut off with exit 124.**
Commands stop after the **Timeout** in Dashboard → Execution (120 seconds by default, up to 30 minutes). Raise it for long builds and test runs; run servers and watchers yourself in a terminal.

**The model did work I only asked about.**
Ask as a question ("how do I…?") and it should explain and offer instead. If it still acts, Reject the command and say so; consider setting the project back to Supervised (Dashboard → Execution).

**The cost shows "+".**
Some calls had no known price. Set the model's prices in **Models**.

**Memory says "nothing new" when I expected an update.**
The chat had nothing durable to add, or it was very short, or it was a Workspace chat. Use **Update now** to re-read the latest chat, or edit the memory yourself.

**`pytest` errors about `TestClient` when developing Optimux.**
Run the tests inside the virtual environment, with the pinned requirements installed (`pip install -r requirements.txt`).

## Glossary

- **Token**: a piece of a word; models are billed per token read (input) and written (output).
- **Cached tokens**: input the provider recognizes from a recent call; billed at a fraction of the price.
- **Thinking tokens**: output the model spends reasoning before answering; billed as output.
- **Turn**: one request and its reply.
- **Step**: one model call inside a turn.
- **Tier**: Simple or Complex, the two kinds of model Optimux routes between.
- **Conductor**: the small call that picks the tier (and Auto skills) for each new message.
- **Escalation**: moving a request from Simple to Complex when Simple gets stuck.
- **Fallback**: switching tier because a provider failed.
- **Cooldown**: a pause during which a failing model is skipped.
- **Pin**: fixing a chat's tier with `/simple` or `/complex`.
- **Override**: choosing a specific model for your requests in the chat's model selector.
- **Workspace**: the folder that holds your projects; selecting *Workspace* in the menu means no project is active, and you list, create, switch and archive projects there.
- **Project**: one folder inside the Workspace, with its own memory, skills, chats, costs and budget.
- **Sandbox**: bubblewrap confinement for commands: only the working folder can change, your home folder is hidden.
- **Curator**: the background job that keeps project memory up to date (shown as *auto* in memory history, *curator* in Usage).
- **Skill**: reusable instructions run with `/name` (Manual) or picked automatically (Auto).
- **Budget**: a monthly cost limit per project, with Block or Warn.
