# 🤖 Using an AI with DBV Unreal AI

> 🌐 [Español](./IA.md) · **English** · [← Back to the README](../README.en.md)

The AI assistant in **DBV Unreal AI** is **optional**. With nothing configured, the application works exactly the same, locally. This guide explains **what you need on your computer** depending on the AI you want to use.

## The essentials in one table

| I want to use… | What I need to install or have | Does anything leave my computer? | Does it cost money? |
| --- | --- | --- | --- |
| **A local AI** (Ollama, LM Studio, llama.cpp…) | The server program and at least one downloaded model | No | No (it uses your CPU/GPU and disk) |
| **Claude, ChatGPT, Gemini or OpenRouter with an API key** | An API key from that provider | Yes, to the provider | Yes, pay-per-use at the provider's rates |
| **My subscription** (Claude Pro/Max, ChatGPT Plus, Gemini / Google One, Copilot) | That service's **agent** installed and signed in: Claude Code, Codex, Gemini CLI, Google Antigravity or GitHub Copilot CLI | Yes, to the agent's service | Covered by your subscription |

> ⚠️ **A subscription is not an API key.** Paying for Claude Pro, ChatGPT Plus or Gemini does not give you an API key (those are bought separately). With a subscription, the route is the **installed agent** (third row).

Everything is set up on the **Connect an AI** screen, which opens from the application's AI button. When it opens, DBV Unreal AI **detects what you already have** (Ollama, LM Studio and the agents) and marks it with ✓; anything it does not find appears with a **How to install** button. This detection only happens when you open that screen, never when the application starts.

The screen has three blocks, one per row of the table: **Local AIs (100% Offline)**, **Subscription AIs (CLI Agents)** and **Cloud AIs with API Key**.

---

## 1. A local AI (nothing leaves your computer)

This is the most private option: your documents never leave your machine and there is no per-use cost. In exchange, quality depends on the size of the model and on your hardware.

### Ollama

1. Install [Ollama](https://ollama.com/download).
2. Download a model, for example: `ollama pull qwen2.5:3b` (or `llama3`).
3. Check what you have installed with `ollama list`.
4. Open **Connect an AI**. If Ollama is running, it appears with ✓ and a **Use** button. Pick the model from the list, press **Test connection** and **Save**.

Ollama listens on `http://localhost:11434`. The application talks to it through its **native API** (`/api/chat`) and sets the context size itself, because Ollama defaults to a small one (2,048–4,096 tokens) and silently truncates whatever does not fit.

### LM Studio

1. Install [LM Studio](https://lmstudio.ai), download a model and **start its local server** (*Developer / Local Server* tab).
2. It listens on `http://localhost:1234`; the application detects it just like Ollama.

### Your own OpenAI-compatible server (llama.cpp, vLLM, Jan…)

Any server that offers the OpenAI API will do. The typical case is `llama-server` from [llama.cpp](https://github.com/ggml-org/llama.cpp) with a `.gguf` model you downloaded yourself. **This kind of server is not detected automatically: you have to add it by hand.**

1. **Connect an AI → Add a cloud AI (API key)…** *(that is the button's name, but it opens a form with every provider)*.
2. Under **Provider**, choose **OpenAI-compatible server (local or your own)**.
   - ⚠️ **Do not choose "Ollama"** for a server that is not Ollama: that mode uses a different protocol and the application will not understand the reply. Also, the provider of an existing connection **cannot be changed when editing**: create a new one instead.
3. Fill in the form:

   | Field | Value |
   | --- | --- |
   | Name | whatever you like |
   | Address | `http://127.0.0.1:8080/v1` (your server's port, **ending in `/v1`**) |
   | API key | empty, unless you started the server with `--api-key` |
   | Model | the `id` returned by `curl http://127.0.0.1:8080/v1/models` |
   | Context (tokens) | the server's `n_ctx` divided by its slots (see below) |
   | Tools | *Detect* |

4. **Test connection** and **Save**. Make the connection active and pick it in the panel's selector.

The form values (model, context, tools) can be looked up with a few commands: see [Finding out the form values](#finding-out-the-form-values).

**Three common llama.cpp pitfalls:**

- **The context is not `n_ctx_train`.** `/v1/models` shows `n_ctx_train`, the maximum the model was trained with, not what your server has. The real value is the `-c` flag you started it with.
- **Slots split the context.** With several slots (`-np`), the context is divided among them; with `-np 4` and `-c 32768`, each request gets 8,192. To give a single conversation all of it: `-np 1`.
- **"Thinking" models can look mute.** Some models first write their reasoning into a separate field (`reasoning_content`) and leave the answer (`content`) empty until they finish. The application shows `content`, so you see an empty reply while the model burns hundreds or thousands of tokens. Start the server with `--reasoning-budget 0` to turn reasoning off.

A reasonable launch example:

```bash
llama-server -m model.gguf -c 32768 -np 1 --reasoning-budget 0 --port 8080
```

### What to expect from a local model

- **Tools.** With a model that supports them, the AI looks through the documents in the folder on its own and proposes changes that you review before they are applied. Without tools, the assistant is still useful for conversation and for working on the context it is sent, but it does less by itself. The form's *Tools* field detects them; if detection fails, you can force it to *Yes* or *No*.
- **Size.** Models of 2–3 billion parameters (around 2–3 GB) answer quickly on a laptop but fall short on long or complex proposals. If answers come out weak, try a larger model before touching the configuration.
- **Context.** A 4,096-token context is the bare minimum and falls short with long documents or images. 8,192 is comfortable for working; 32,768, generous.
- **Memory.** A bigger model or a larger context needs more RAM or VRAM. Start small and scale up.

---

## Finding out the form values

To connect a local AI, the form asks for three things: **model**, **context** and whether it supports **tools**. You look them up on your own computer with the commands below, and the result is what goes into each field.

> In **PowerShell**, use `curl.exe` (with the extension): plain `curl` is an alias for a different command and does not return the same thing. In CMD, macOS and Linux, `curl` works.

### Ollama (port 11434)

| I want to know… | Command | Form field |
| --- | --- | --- |
| Which models I have downloaded | `ollama list` | **Model**: the full `NAME` column (for example `qwen2.5:3b`; `llama3:latest` also works as `llama3`) |
| The same, through the API | `curl http://localhost:11434/api/tags` | — |
| Which models are loaded in memory right now | `ollama ps` | — |
| Details of a model (architecture, parameters, maximum context, quantization) | `ollama show qwen2.5:3b` | **Context**: the maximum shown is the model's; choose a value equal to or lower than what fits in your memory |
| Download a new model | `ollama pull qwen2.5:3b` | — |

The application **sets the context itself** with Ollama, so the *Context* field is what you decide, not whatever Ollama has configured. If you leave it empty, it uses a safe default (4,096).

### LM Studio (port 1234)

With its local server running:

```bash
curl http://localhost:1234/v1/models      # each model's "id" → Model field
lms ls                                    # downloaded models (if you have its `lms` tool installed)
```

The context is set in LM Studio when the model is loaded (*Context Length* setting); copy that number into the form.

### Your own server with llama.cpp (`llama-server`)

With the server running (the default port is `8080`):

```bash
curl http://127.0.0.1:8080/v1/models      # "data" → "id": model name → Model field
curl http://127.0.0.1:8080/props          # context, slots and capabilities
```

And in PowerShell, ready to use:

```powershell
# Model name → Model field
(curl.exe -s http://127.0.0.1:8080/v1/models | ConvertFrom-Json).data.id

# Context, slots, tools and images
$p = curl.exe -s http://127.0.0.1:8080/props | ConvertFrom-Json
"n_ctx=$($p.default_generation_settings.n_ctx)  slots=$($p.total_slots)  tools=$($p.chat_template_caps.supports_tools)  vision=$($p.modalities.vision)"
```

| Value returned | What it means | Form field |
| --- | --- | --- |
| `id` in `/v1/models` | Model name (usually the `.gguf` file) | **Model** |
| `n_ctx` in `/props` | The server's **total** context (the `-c` flag) | **Context (tokens)**, divided by `total_slots` |
| `total_slots` in `/props` | Parallel slots: each request gets `n_ctx / total_slots` (with 4 slots and 32,768, that is 8,192). With `-np 1`, all of it | Divide `n_ctx` by this number (see "Three common llama.cpp pitfalls", above) |
| `supports_tools` in `/props` | Whether the model supports tools | **Tools**: leave it on *Detect*; force it to *No* if you see it fail |
| `vision` in `/props` | Whether the server has vision (`--mmproj`) | — |
| `n_ctx_train` in `/v1/models` | The context the model was **trained** with: **not the server's** | Do not use it |

### The "Test connection" button

It is the definitive check: if the server answers and the address is right, it returns the real list of models. For Ollama and LM Studio, that list appears in the **Model** field's drop-down; for your own server, check that the name you type is one of those returned by `/v1/models`.

---

## 2. In the cloud, with your API key

To use a provider's model with an **API key**:

| Provider | Where to get the key | Address (already preset) |
| --- | --- | --- |
| Anthropic (Claude) | Anthropic console | `https://api.anthropic.com/v1` |
| OpenAI (ChatGPT) | OpenAI platform | `https://api.openai.com/v1` |
| Google (Gemini) | Google AI Studio | `https://generativelanguage.googleapis.com/v1beta/openai` |
| OpenRouter | openrouter.ai | `https://openrouter.ai/api/v1` |

**Connect an AI → Add a cloud AI (API key)…** → choose the provider → paste the key → **Test connection** → choose the model from the list the provider itself returns → **Save**.

- **The key** is stored in the **system credential store** (Windows Credential Manager, macOS Keychain, Secret Service on Linux), never in a file or in `localStorage`. When you edit a connection, the key field is empty: leaving it that way keeps the stored one. Deleting the connection also deletes the key.
- **Privacy:** to answer, the context (open document, selection and whatever you attach) is sent to the provider. **The first time per project and provider, the application asks you** before sending anything. You can remove any item from the context in the panel itself.
- **Cost:** billed by the provider, per use.

---

## 3. With your subscription: installed agents

If you pay for **Claude Pro/Max, ChatGPT Plus, Gemini / Google One or GitHub Copilot**, you do not need an API key: DBV Unreal AI can talk to that service's **command-line agent**, which uses your account. The application **never sees or stores your credentials**: the agent itself does the sign-in. The connection uses the open [ACP (Agent Client Protocol)](https://agentclientprotocol.com).

| Agent | What must be installed | How the application launches it |
| --- | --- | --- |
| **Claude Code** | Claude Code and **Node.js** (includes `npx`) | `npx -y @agentclientprotocol/claude-agent-acp` |
| **Codex** (OpenAI) | Codex and **Node.js** (includes `npx`) | `npx -y @agentclientprotocol/codex-acp` |
| **Gemini CLI** | Gemini CLI | `gemini --acp` |
| **Google Antigravity** | Antigravity CLI (`agy`) **and its ACP server** (`agy_acp_server`, installed separately: [see below](#google-antigravity-installing-its-acp-server)) | `agy_acp_server` |
| **GitHub Copilot CLI** | Copilot CLI (the `copilot` command that comes with VS Code is **not enough**: [see below](#github-copilot-vs-codes-copilot-command-is-not-the-cli)) | `copilot --acp` |

Install links: [Claude Code](https://docs.anthropic.com/en/docs/claude-code/setup) · [Codex](https://github.com/openai/codex) · [Gemini CLI](https://github.com/google-gemini/gemini-cli) · [Antigravity CLI](https://antigravity.google/product/antigravity-cli) · [Copilot CLI](https://docs.github.com/en/copilot/how-tos/copilot-cli/set-up-copilot-cli/install-copilot-cli) · [Node.js](https://nodejs.org).

**Steps:**

1. Install the agent (and Node.js if it needs it) so that it is on your system's `PATH`.
2. **Open it once in a terminal** and sign in with your account. The application cannot sign in for you.
3. Open **Connect an AI**. The agent appears under **Subscription AIs** with ✓ *installed* and a **Connect** button.
4. The first time may take a while: for Claude Code and Codex, their adapter is downloaded with `npx`.
5. If the agent asks you to **sign in** when it connects (Antigravity and Codex may ask the first time), the application requests it with the agent's usual method (for example *Log in with Google* or *Login with ChatGPT*): if a browser opens, finish there. The agent itself keeps the session.
6. Optional: once the agent is connected, the **⚙️** button lets you pick the **model** and **reasoning level**. The list is asked from the agent itself the first time you open the screen; **🔄** asks again. Next to the agent's name you will see a summary of the chosen model and level.

### GitHub Copilot: VS Code's `copilot` command is not the CLI

VS Code with Copilot puts a `copilot` command on the `PATH` that is **only a launcher**: it runs the Copilot CLI if it is installed and, if not, says *"GitHub Copilot CLI was not found"*. The application knows this and, when there is no CLI behind it, shows Copilot as *not installed*. Install the real CLI in any of these ways ([official guide](https://docs.github.com/en/copilot/how-tos/copilot-cli/set-up-copilot-cli/install-copilot-cli)):

| System | Command |
| --- | --- |
| Windows | `winget install GitHub.Copilot` |
| macOS and Linux | `brew install --cask copilot-cli` |
| Any (Node.js 22 or later) | `npm install -g @github/copilot` |

Then open it once with `copilot` in a terminal, sign in with your GitHub account and reopen **Connect an AI**.

### Google Antigravity: installing its ACP server

The Antigravity CLI (`agy`) **does not speak ACP on its own**: a separate program, **`agy_acp_server`**, does, and Google publishes it in the [ACP registry](https://github.com/agentclientprotocol/registry/blob/main/antigravity-acp/agent.json). If you only have `agy`, the application shows Antigravity as *installed, but without its ACP server* and it cannot be connected.

1. **Install [Antigravity CLI](https://antigravity.google/product/antigravity-cli)**, open it once with `agy` in a terminal and sign in with your Google account.
2. **Download the ACP server** for your system (version 1.4.4; the latest is always in the [registry](https://github.com/agentclientprotocol/registry/blob/main/antigravity-acp/agent.json)):

   | System | Download |
   | --- | --- |
   | Windows x64 | [agy-acp-server-1.4.4-windows-x86_64.zip](https://dl.google.com/agy-extensions/releases/windows/agy-acp-server-1.4.4-windows-x86_64.zip) |
   | Windows ARM | [agy-acp-server-1.4.4-windows-arm64.zip](https://dl.google.com/agy-extensions/releases/windows/agy-acp-server-1.4.4-windows-arm64.zip) |
   | macOS Apple Silicon | [agy-acp-server-1.4.4-darwin-arm64.zip](https://dl.google.com/agy-extensions/releases/macos/agy-acp-server-1.4.4-darwin-arm64.zip) |
   | macOS Intel | [agy-acp-server-1.4.4-darwin-x86_64.zip](https://dl.google.com/agy-extensions/releases/macos/agy-acp-server-1.4.4-darwin-x86_64.zip) |
   | Linux x64 | [agy-acp-server-1.4.4-linux-x86_64.zip](https://dl.google.com/agy-extensions/releases/linux/agy-acp-server-1.4.4-linux-x86_64.zip) |
   | Linux ARM | [agy-acp-server-1.4.4-linux-arm64.zip](https://dl.google.com/agy-extensions/releases/linux/agy-acp-server-1.4.4-linux-arm64.zip) |

3. **Unzip the whole archive** (it contains more than one file and they must stay together) into this folder, where the application looks for it:

   | System | Folder |
   | --- | --- |
   | Windows | `%LOCALAPPDATA%\agy\acp-server` |
   | macOS and Linux | `~/.local/share/agy-acp-server` |

   On **Windows**, from PowerShell (Windows x64; for ARM replace `x86_64` with `arm64`):

   ```powershell
   $zip = "$env:TEMP\agy-acp-server.zip"
   Invoke-WebRequest https://dl.google.com/agy-extensions/releases/windows/agy-acp-server-1.4.4-windows-x86_64.zip -OutFile $zip
   Expand-Archive $zip -DestinationPath "$env:LOCALAPPDATA\agy\acp-server" -Force
   ```

   On **macOS or Linux** (replace the zip name with your system's):

   ```bash
   mkdir -p ~/.local/share/agy-acp-server && cd ~/.local/share/agy-acp-server
   curl -LO https://dl.google.com/agy-extensions/releases/macos/agy-acp-server-1.4.4-darwin-arm64.zip
   unzip -o agy-acp-server-*.zip && chmod +x agy_acp_server.par
   ```

4. Reopen **Connect an AI**: Antigravity appears with ✓ *installed* and the **Connect** button.
5. The first time you write to it, the server asks to **sign in** and the application requests it with your Google account (*Log in with Google*): if a browser opens, finish there.

> Any other folder on your `PATH` works too. Third-party adapters that "wrap" `agy` are not supported: they rely on an undocumented `agy` mode and Google has not said whether its terms allow it.

**How it works:**

- The application launches the agent **with the document's folder as its working directory**; it is closed when you close the document or the application.
- **Permissions:** whenever the agent asks permission for something (run a command, edit, read), the application shows it to you with what it is asking for. You can **Allow once**, **Always allow in this conversation** or **Deny**. Nothing is approved on its own, and anything outside the folder is denied.
- **Safety for your files:** before each turn, the application saves a **restore point** of the folder's text files. Whatever the agent changes directly on disk shows up afterwards under the heading **"The agent changed N documents on disk"**, with its differences and **Undo** per file or all at once.

---

## Privacy at a glance

| Route | What leaves your computer |
| --- | --- |
| Local AI | Nothing. The conversation never leaves your machine. |
| Cloud API | The context that is sent, to the provider. You are asked the first time per project. |
| Agent with subscription | Whatever the agent sends to its service. The application does not control its network traffic; permissions do pass through it. |

The direct models' tools (local and API) **cannot reach the network or run programs**: they only read the folder and propose changes that you review hunk by hunk before applying them, with **Undo**.

## Common problems

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| I type and **nothing answers** (own server) | Provider set to *Ollama* instead of *OpenAI-compatible* | Create a new connection with the right provider |
| Empty reply and many tokens "received" | The model reasons and never gets to write `content` | Start the server with `--reasoning-budget 0` |
| "Local server not running" | Ollama, LM Studio or your server is not running | Start it and **Test connection** again |
| Address error or 404 with your own server | Missing `/v1` at the end of the address | `http://127.0.0.1:PORT/v1` |
| Invalid key | Key pasted wrongly or from another provider | Paste it again; a subscription does not work as a key |
| An agent does not appear or will not connect | It is not on the `PATH`, Node.js is missing or you have not signed in | Install it, open it once in a terminal and reopen **Connect an AI** |
| The agent says it needs Node.js | Claude Code and Codex use `npx` | Install [Node.js](https://nodejs.org) |
| Copilot shows *not installed* although `copilot` exists, or "GitHub Copilot CLI was not found" | Only VS Code's `copilot` launcher is there, without the CLI | Install the CLI: [instructions](#github-copilot-vs-codes-copilot-command-is-not-the-cli) |
| Antigravity shows *without its ACP server*, or "Antigravity needs its ACP server" | Only the `agy` CLI is installed | Install `agy_acp_server`: [instructions](#google-antigravity-installing-its-acp-server) |
| Codex answers "Internal error" | An old version of the application, with the `@zed-industries/codex-acp` adapter, which does not understand current models | Update the application: the current version uses `@agentclientprotocol/codex-acp` |
| The model forgets the start of the document | Context too small | Raise the server's context and the **Context (tokens)** field |

<!-- dbv-ia:fin-guia-comun · Everything above comes from dbv-specs-ops/docs/templates/IA.en.template.md (do not edit it here: change the template and sync with scripts/sync-ai.mjs). Whatever you put below is specific to this application and is kept. -->

## What is specific to DBV Unreal AI (Unreal and Tripo)

- **The agent arrives already connected to Unreal:** the app gives it its own MCP server (`dbv-unreal-ai`), with the editor tools, the library and the whole Tripo API.
- **What it generates is visible:** if the agent starts a Tripo job, the conversation shows its card with the progress and the console of what is sent.
- **Nothing changes without your permission.** Queries (listing actors, reading the scene) run on their own; anything that changes the project appears in a card with the full detail (the whole Python code, the parameters) and waits for your "Allow". Python is checked first against the real API of your engine version.
- **Nothing is spent without your permission.** Every Tripo operation (generate, rig, animate, convert…) first shows its cost from Tripo's price list and exactly what will be sent. The per-session credit cap is set in Settings.
- **Reference images and documents.** With 📎 in the conversation you can attach images and documents. A vision model sees the image; one without vision gets its name and path, and the app tells you. Either way the AI can use the image to generate a model with Tripo.
- **From outside the app.** Settings → **Use DBV Unreal AI from other agents (MCP)** gives you the configuration block for Claude Code, Cursor or Gemini CLI with the exact path of the executable.
- **Spending few tokens (v0.3.0).** Everything a tool returns stays in the conversation, and the agent sends it again at every step. That is why the app gives the AI a compact form of the toolsets (one line per tool), cuts huge results while saying how to ask for less, and takes lighter captures. At the foot of each answer you will see "Tools: N calls · X KB (~Y tokens, approx.)". To spend less, ask for specific things ("how many lights are there", not "describe everything") and pick in ⚙️ a model and reasoning level that fit the task.
- **An agent that sees the editor twice.** If the project folder has a `.mcp.json` (or another agent configuration) pointing at the editor MCP server, like the one the Convai "Set Up AI Coding" assistant writes, the Project view warns you. That direct access duplicates the tools, spends more and skips the Python check and your approvals. The app does not touch those files: to avoid it, remove that server or do not add the Convai instructions.
- **Remembering several things at once.** "Remember" and the AI can propose several memory entries in one card: you check the ones to save, edit them and discard the rest.

### Convai: characters that talk

With the **Convai** plugin (from Fab, UE 5.8 or later) a MetaHuman can talk with you by voice, move its lips and perform actions. The app needs no Convai key: the plugin signs in by itself when you log in to its window inside the editor, and the app uses its tools through the same editor MCP server.

- **Check it:** the Project view has a **Convai** section that says whether the plugin is enabled, whether the editor publishes its tools and guides, and whether you are signed in. It also warns if `Config/DefaultEngine.ini`, where the plugin stores the key, is tracked in git: do not push it to a public repository.
- **Register characters:** in **Settings → Convai** add each character with a name and its Character ID from the Playground. The help (F1 → Convai) has the full tutorial.
- **Set it up:** ask "Make BP_VictoriaNew be Victoria" (the registered name). The AI reads the Convai guides first and asks you for the character's **Character ID**, which you create in the Playground at [convai.com](https://convai.com) (it never invents one). Each step asks for your permission. These actions **save Blueprints**: "Undo this turn" may not revert them, so keep the project under version control.
- **Level zones:** ask "define the zones of this level". The AI proposes named places with a description ("the kitchen: the long table and the wood oven"), you review them in a card and, when you accept, they are created as markers in the `DBV/Zones` Outliner folder. With Convai, the character knows them and can walk there ("take me to the kitchen"). They can be undone.
- **Talking to the character** happens in **Play**, inside Unreal and with the microphone, not in the app.

### New in v0.3.0 for the AI

- **Editing and compiling the project code.** The AI can propose changes to your project's C++ (`Source/`, including `*.Build.cs`), Python (`Content/Python/`) and the `.ini` files in `Config/`, as diffs you review before anything is written. It never touches `.uasset` or `.umap`, anything outside the project, or anything under `Plugins/`. When you accept a C++ change, the app compiles: with **Live Coding** if only `.cpp` files change, or, if headers or module rules change, it asks you to close the editor, compiles with UnrealBuildTool and offers to reopen it. If it does not compile, the errors go back to the AI on their own at most twice in a row. An agent using `--mcp` from outside gets `compile_project_code`.
- **Recipes.** The **📋 Recipes** button in the conversation offers guided tasks: *Test level*, *Tripo character with animations*, *Walk through a World Labs world*, *MetaHuman that talks with Convai* and *Diagnose a runtime failure* (it measures what happens while you play, crosses it with what you notice and confirms the cause before changing anything). The AI does them step by step, asking approval for each change, and at the end checks in the editor what is done and what is missing (`recipe_check`). An agent connected to the editor also sees them as Agent Skills (`ListSkills`).
- **Offline Unreal guides.** In **Settings → Knowledge** you can choose a local copy of the Unreal 5.8 guides (the MCPCLiente format). The AI searches it with `search_unreal_guides` offline and cites the URL of each fragment. The app does not download or bundle any Epic documentation.
- **"Improve with AI" in Generate.** Next to the Tripo and World Labs prompt, it turns a short idea into a detailed description for each service. It does not generate anything: you review the text and press Generate. With an agent too: it runs aside, without going through the conversation, and the text comes back to the field.
- **Fewer approvals with agents.** Read-only queries of the app server (looking at the scene, listing tools, checking a recipe…) no longer ask for permission: the conversation shows "✓ Read-only, no approval needed". Anything that modifies, runs Python or spends credits still asks.
- **Chinese.** The interface, the help and the AI answers can be in Simplified Chinese (中文).

### New in v0.3.1 for the AI

- **Each conversation, its own session.** With an agent (Claude Code, Codex, Antigravity…), creating a new conversation, switching between them or deleting one closes the agent's session and opens a clean one. A new conversation no longer carries over what was said in another or spends its quota, and if you reopen an old one the agent gets a bounded summary of what was said. The token counter in the footer belongs to the conversation you have open.
- **The model you see is the one used.** If the connection stored a generic name ("claude", "default"), the app swaps it for the model the interface shows instead of letting the agent use the one in its global settings.
- **Paste and drop images.** `Ctrl+V` in the text box with a screenshot, or drag images and text documents onto the conversation. Images (PNG, JPG, WebP, up to 10 MB) show a thumbnail; if the model has vision it sees them, and because they are saved in the system temporary folder (the last 20) the AI can use their path with Tripo. A file that is neither an image nor text is refused with a warning.
- **`.md` files too.** Besides `Source/`, `Content/Python/` and `Config/*.ini`, the AI can propose changes to `README.md` and the other `.md` files at the root of the Unreal project and to those under `docs/`, with the same diff you review before anything is written. `.md` files in other folders are still refused.
- **DBV header on what it creates.** Every new file the AI creates in `Source/`, `Content/Python/` or in the allowed `.md` files starts with the standard 6-line DBV Unreal AI header (name, copyright, MIT license and dbv-specs-ops).
- **World Labs worlds that are not lost.** If you close the app, or an agent closes its session, with a world half-done, it resumes and downloads to the library when you reopen it. If you have not saved the World Labs key yet, it stays "running" until you add one.

### New in v0.5.0 for the AI: Dressing MetaHumans and Autonomous Play-Testing

- **Dressing a MetaHuman with a single deterministic tool (`unreal_dress_metahuman`).** The AI uses a single deterministic pipeline (`outfit/pipeline.py`) instead of improvising code with `run_python`. The process executes 5 ordered steps:
  1. *Safe character copy:* creates `BP_<Name>_DBV` to preserve the original Blueprint intact.
  2. *Slot rules:* removes or masks colliding garments (e.g. hides `Legs` when equipping a long dress).
  3. *Clean skin and body trimming:* replaces painted underwear textures and trims body triangles that might poke through.
  4. *Conforming and bone weight transfer:* transfers bone weights (`INPAINT_WEIGHTS`) for tops, pants, and footwear, or builds physical cloth simulation with Chaos Cloth for skirts and dresses.
  5. *Final validation:* measures clearances, penetrations, and open border seams.
- **Explicit MetaHuman target (`REQ-83`).** The AI never guesses or equips blindly to "the first actor in the level". It queries `unreal_list_metahumans`: if exactly one character exists, it selects it and informs you; if several exist, it asks you before equipping; if none exist in the level, it imports the garment to the library without equipping.
- **Garment kinds and cuts (`REQ-84`).** Supports five distinct categories with tailored anatomical fitting: `top`, `pants`, `skirt`, `dress`, and `shoes`, accommodating diverse body cuts (`male`, `female`, `neutral`) across all MetaHuman archetypes (`f_med_nrw`, `m_tal_nrw`, etc.).
- **Two-sided materials, seam welding, and 4 LODs (`REQ-81`).** Garments undergo vertex welding, two-sided material override (`override_two_sided=True`) to prevent invisible backs or collars, and automatic generation of 4 LOD levels synchronized with the MetaHuman body.
- **Automatic cloth simulation with Chaos Cloth (`REQ-87`).** For skirts and dresses, procedurally generates a simplified simulation mesh, creates Cloth Asset and Dataflow graph without modal popups, and hooks `ChaosClothComponent` in `BeginPlay`, enabling dynamic cloth flapping during play.
- **Automated validation and structured report (`unreal_validate_metahuman_outfit` / `REQ-89`).** Measures minimum and median body clearances, verifies collision assets, and captures 3-angle viewport screenshots (front, side, and back). If the report returns warnings or penetrations, the AI explains them transparently rather than passing them as valid.
- **Packaging constraints (`P-20` / `R-39`).** Skeletal deformation outfits (`InpaintWeights`) package and run seamlessly across Windows, Android, and Meta Quest VR. Dynamic cloth simulation requires enabling the runtime Chaos Cloth plugins in the project.
- **Autonomous Play-testing in PIE (`unreal_playtest` / `REQ-82`).** Runs non-blocking Play-In-Editor game tests without locking the Unreal main thread, collecting telemetry and screenshots, and detecting world boundary falls (`fell_out_of_world`).

### Black box: debug what happens while you play (v0.5.0)

For a failure that only happens **while the game runs** ("it trembles", "it sometimes jumps", "it stutters", "it does not follow"), the AI measures before changing anything. Press **⏺ Black box** next to "Playtest" (modes: *In the editor (PIE)*, *Session already running*, *Choose what to record…*) or describe the failure in the conversation.

- **How it works.** The AI asks what you noticed, proposes a plan (`session_plan`: what to record and what you should do), records while you play (`session_start`), notes your marks and, when you finish, analyses (`session_analyze`) and answers in three blocks: *what you noticed / what the data says / conclusion*. **It only reads the game: it changes nothing in the project.** Approving `session_start` is your permission to record and analyse.
- **While recording.** The conversation is busy with the AI's turn and you cannot type. Click **once inside the game** so it gets the keyboard, play, and press **F10 inside the game** to mark a moment without losing focus (the key can be changed with `mark_key` in the plan; F9 was avoided because many screenshot tools use it). A panel at the bottom right shows the time, the marks and the **Mark moment** and **Finish** buttons; clicking it takes the keyboard away from the game, so use it mainly to finish. Recording also ends if you close Play.
- **What is recorded.** Only what the plan accepts: your character, the camera, specific objects or sockets, Blueprint variables and performance (FPS, frame time), plus events (marks, pause, movement mode, what the character stands on). Default limits: 10 minutes or 500 MB per session and the last 20 sessions, in `Saved/DBVUnrealAI/Sessions/` of your project. A failing signal is turned off with a single warning and never interrupts the game.
- **No slowdown when focus is lost.** While recording it removes "Use less CPU when in background" (in memory only; it restores it when done). If the editor is still slow, the analysis says so.
- **What the analysis says and when to trust it.** `gaps` always comes first: it measures whether the measurement itself is reliable (low FPS, hitches, pauses, **stretches of seconds at a few FPS**). If it says no, the AI tells you and proposes repeating with the editor in front; it does not present that data as certain. Then: `frame_budget`, `stillness` (jitter at rest), `oscillation` (a loop between two values), `jumps`, `follow` (does A follow B), `transitions`, `timeline` and `around_marks` (what happens right around each of your marks). Correlation is not cause: a mark coincides with a hitch if the same action caused both.
- **With agents and other clients.** The ten `session_*` tools (`session_plan`, `start`, `status`, `mark`, `stop`, `wait`, `analyze`, `query`, `list`, `delete`) are published the same way by the built-in assistant and the own MCP server; agents (Claude Code, Codex…) can record and analyse with them. Reading files works with the editor closed.
- **Limits of this version.** Only in PIE or in a session already open in the editor (not in an installed build or with a VR headset: coming in v0.5.1/0.6.0, together with isolating a system to test it and comparing two recordings). Tight garments (shirts and trousers) are **experimental**: the shell that measures well does not always look good. Skirts, dresses and loose garments work better.

### Animations from text with Kimodo (v0.8.0)

- **Generate only in 5.9 (`unreal_generate_animation`).** The AI writes the text in English and in third person ("A person walks forward and waves with the right hand."), one action or a short chain per request, and puts the length in `duration_s`, not in the text. Your original sentence is kept separately. The app sends the text as is and shows it in the job console. Generation runs in the background in `generation_jobs`: the first time downloads about 17.5 GB and later ones take about 10 s.
- **Review by recording.** Before calling it good, the AI plays it on the character and **records** the viewport. Single screenshots after moving the Sequencer time repeat the same pose and mislead. If it does not match the text, it tries another seed before rewriting it.
- **5.8.4 imports, it does not generate.** The app enforces it in code: if the AI tries to generate another way (an invented Kimodo toolset or Python), the call never reaches the editor and the AI gets the steps that do work. `unreal_import_animation` picks the skeleton that fits the bones, reports dropped corrective bones and asks when several fit. `unreal_retarget_animation` takes it to another character with the IK Retargeter.
- **The token never goes through the conversation.** If it is missing, the AI sends you to "How to set up Kimodo" in the Project view.
- **The same tools for agents:** `unreal_generate_animation`, `unreal_list_generated_animations`, `unreal_export_animation`, `unreal_import_animation` and `unreal_retarget_animation` are in the built-in assistant and in `--mcp`.
