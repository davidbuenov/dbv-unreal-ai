<p align="center"><img src="src/assets/logo.png" alt="Unreal Dev Community Málaga" width="128" height="128"></p>

# DBV Unreal AI

**[🇪🇸 Español](./README.md) · 🇬🇧 English**

[![Website](https://img.shields.io/badge/Website-davidbuenov.github.io%2Fdbv--unreal--ai-0969da?style=flat&logo=googlechrome&logoColor=white)](https://davidbuenov.github.io/dbv-unreal-ai/en/)
[![Releases v0.10.0](https://img.shields.io/badge/Releases-v0.10.0-2ea44f?style=flat&logo=github&logoColor=white)](https://github.com/davidbuenov/dbv-unreal-ai/releases)
[![Microsoft Store](https://img.shields.io/badge/Microsoft_Store-9N5LS7ZKGTH5-0078D7?style=flat&logo=windows&logoColor=white)](https://apps.microsoft.com/detail/9n5ls7zkgth5?hl=en-EN&gl=EN)
[![status](https://img.shields.io/badge/status-stable_%7C_v0.10.0-brightgreen?style=flat)](https://github.com/davidbuenov/dbv-unreal-ai/releases/tag/v0.10.0)
[![License MIT](https://img.shields.io/badge/License-MIT-green.svg?style=flat)](./LICENSE)
[![Windows](https://img.shields.io/badge/Windows-10_%2F_11_(Microsoft_Store)-0078D7?style=flat&logo=windows&logoColor=white)](https://apps.microsoft.com/detail/9n5ls7zkgth5?hl=en-EN&gl=EN)
[![macOS](https://img.shields.io/badge/macOS-Universal_(.dmg)-000000?style=flat&logo=apple&logoColor=white)](https://github.com/davidbuenov/dbv-unreal-ai/releases/latest)
[![Linux](https://img.shields.io/badge/Linux-AppImage_%7C_.deb-E95420?style=flat&logo=linux&logoColor=white)](https://github.com/davidbuenov/dbv-unreal-ai/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-1.80+-b7410e?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-FFC131?style=flat&logo=tauri&logoColor=black)](https://v2.tauri.app)
[![Unreal Engine](https://img.shields.io/badge/Unreal_Engine-5.8+-0E1128?style=flat&logo=unrealengine&logoColor=white)](https://www.unrealengine.com)
[![World Labs](https://img.shields.io/badge/World_Labs-Marble_3DGS-1A1A1A?style=flat&logoColor=white)](https://www.worldlabs.ai)
[![Tripo 3D](https://img.shields.io/badge/Tripo_3D-v3.1_AI-6366F1?style=flat&logoColor=white)](https://www.tripo3d.ai)
[![Python](https://img.shields.io/badge/Python-3.11+-3776AB?style=flat&logo=python&logoColor=white)](https://www.python.org)
[![Three.js](https://img.shields.io/badge/Three.js-3D_Viewer-000000?style=flat&logo=threedotjs&logoColor=white)](https://threejs.org)
[![framework](https://img.shields.io/badge/framework-dbv--specs--ops-24292e?style=flat&logo=github&logoColor=white)](https://github.com/davidbuenov/dbv-specs-ops)

> Native AI copilot for Unreal Engine 5.9 and 5.8.4, and for UEFN with Verse: connect any AI (local or cloud) to your open project, prepare it when needed and generate assets with Tripo and World Labs, and text-to-animation with Kimodo, straight into the editor.
>
> 🌐 **Official website:** https://davidbuenov.github.io/dbv-unreal-ai/en/

## 📑 Table of Contents

- [Download and install](#install)
  - [Microsoft Store (Windows)](#install-msstore)
  - [macOS](#install-macos)
  - [Linux](#install-linux)
  - [Coming soon: Homebrew and Uptodown](#install-soon)
- [About](#about)
- [Compatible Applications & Ecosystem](#ecosystem)
- [Status](#status)
- [How it works](#how)
- [Animations from text (Kimodo)](#animations)
- [Accessibility](#accessibility)
- [Requirements](#requirements)
- [For developers](#usage)
- [Use it from other agents (MCP)](#mcp)
- [Which AI to use](./docs/IA.en.md)
- [📘 User manual (PDF, in Spanish)](https://davidbuenov.github.io/dbv-unreal-ai/manual/DBV-Unreal-AI-Manual-ES.pdf)
- [Tests](#tests)
- [Project structure](#structure)
- [Changelog](#changelog)
- [Acknowledgements](#thanks)
- [Support the project](#support)
- [License](#license)

---

<a name="install"></a>

## 🚀 Download and install

**You don't need Rust, Node.js or any programming tool.** On **Windows**, install it from the **[Microsoft Store](#install-msstore)**. For **macOS** (Intel and Apple Silicon) and **Linux**, download the installer from the **[latest GitHub Release](https://github.com/davidbuenov/dbv-unreal-ai/releases/latest)**.

You only need **Unreal Engine 5.9** (or 5.8.4) to work on a project and, to chat, an AI (local, with an API key or your subscription): the [`docs/IA.en.md`](./docs/IA.en.md) guide explains each option. [Tripo](https://www.tripo3d.ai) and [World Labs](https://platform.worldlabs.ai) keys are optional and only needed to generate 3D models and worlds.

> **Updates:** on Windows the Microsoft Store handles them; a new version may take a few days to appear there while Microsoft reviews it. On macOS and Linux the app does not update itself: download and install the new version from Releases. Your library, connections and keys are kept.

<a name="install-msstore"></a>
<a name="install-windows"></a>

### 🪟 Windows (Microsoft Store)

Install **DBV Unreal AI** (Windows 10 and 11, 64-bit) for free from the Microsoft Store, officially signed by Microsoft with no SmartScreen warnings and automatic updates:

<p align="center">
  <a href="https://apps.microsoft.com/detail/9n5ls7zkgth5?hl=en-EN&gl=EN" target="_blank">
    <img src="https://get.microsoft.com/images/en-us%20dark.svg" alt="Free download and install on Windows | Microsoft Store" height="56">
  </a>
</p>

- 🇬🇧 **English:** [dbv-unreal-ai - Free download and install on Windows | Microsoft Store](https://apps.microsoft.com/detail/9n5ls7zkgth5?hl=en-EN&gl=EN)
- 🇪🇸 **Español:** [DBV Unreal AI: descarga e instalación gratuitas en Windows | Microsoft Store](https://apps.microsoft.com/detail/9n5ls7zkgth5?hl=es-ES&gl=ES)

<a name="install-macos"></a>

### 🍎 macOS

**[⬇️ Download `DBV.Unreal.AI_x.y.z_universal.dmg` from Releases](https://github.com/davidbuenov/dbv-unreal-ai/releases/latest)** — a single universal binary for Intel and Apple Silicon. Open it and drag **DBV Unreal AI** to **Applications**.

It is neither signed nor notarized (that requires the paid Apple Developer Program), so macOS blocks it the first time ("cannot be opened because the developer cannot be verified"). To open it:

- Right-click (or `Ctrl` + click) **DBV Unreal AI** in Applications → **Open** → confirm in the dialog. Only needed the first time.
- Or, from the Terminal: `xattr -cr "/Applications/DBV Unreal AI.app"` before opening it.

The `DBV.Unreal.AI_universal.app.tar.gz` file in the Release is the same app compressed; the `.dmg` is all you need to install.

<a name="install-linux"></a>

### 🐧 Linux

**[⬇️ Download from Releases](https://github.com/davidbuenov/dbv-unreal-ai/releases/latest)** the package for your distribution (x86_64):

- **`.deb` (Debian, Ubuntu, Linux Mint and derivatives):** `sudo apt install ./DBV.Unreal.AI_x.y.z_amd64.deb` (or double-click it in the file manager). It also installs any missing dependencies, such as WebKitGTK.
- **`.rpm` (Fedora, openSUSE, RHEL and derivatives):** `sudo dnf install ./DBV.Unreal.AI-x.y.z-1.x86_64.rpm` (on openSUSE, `sudo zypper install`).
- **`.AppImage` (any distribution):** make it executable (`chmod +x DBV.Unreal.AI_x.y.z_amd64.AppImage`) and run it. It is portable, no installation needed.

<a name="install-soon"></a>

### 🔜 Coming soon

These channels are not available yet; they will arrive in an upcoming version. In the meantime, use the Microsoft Store (Windows) or the Releases installers (macOS and Linux).

- **🍺 Homebrew (macOS):** `brew install --cask` from a dedicated tap that updates itself with every Release.
- **🟢 Uptodown:** direct download of the latest version for macOS.

---

<a name="about"></a>

## 📌 About

**DBV Unreal AI** (`dbv-unreal-ai`) is a native desktop application (Windows, macOS and Linux) that talks with you and acts on the Unreal Engine 5.9 or 5.8.4 project you have open. It uses the AI you prefer —a local model (Ollama, LM Studio), a cloud API or your Claude Code, Codex or Copilot subscription (Gemini CLI, with paid access)— and connects it to the editor through its built-in MCP server. If the project is not ready yet, the app prepares it for you. It generates 3D models with Tripo and photorealistic worlds with World Labs Marble, keeps them in a local library and brings them into the editor with one click.

**Built with:** Rust, Tauri v2, bundler-free HTML/CSS/JavaScript, Unreal Engine 5.9 and 5.8.4 (MCP + Python + C++).

---

<a name="ecosystem"></a>

## 🔗 Compatible Applications & Connected Ecosystem

**DBV Unreal AI** serves as a native bridge and control center between your game development environment and leading spatial intelligence and 3D generative AI platforms:

| Icon | Application / Platform | Connection Type in DBV Unreal AI | Integrated Capabilities |
| :---: | :--- | :--- | :--- |
| <a href="https://www.unrealengine.com"><img src="docs/assets/unreal-engine.svg" width="40" height="40" alt="Unreal Engine 5.9"></a> | **[Unreal Engine 5.9 and 5.8.4](https://www.unrealengine.com)** | **Native (Local)**<br>MCP HTTP on port 8000+ & Python/C++ | • Real-time bidirectional connection & editor self-diagnostics.<br>• Static Python validation with diff and mandatory approval card.<br>• Free open-source C++ `UDbvGaussianSplatComponent` for 3DGS.<br>• Multi-instance support & single-click turn-based transaction rollback. |
| <a href="https://www.worldlabs.ai"><img src="docs/assets/world-labs.svg" width="40" height="40" alt="World Labs"></a> | **[World Labs (Marble)](https://www.worldlabs.ai)** | **Cloud API / Secure Keyring**<br>Key stored in OS credential vault | • Photorealistic persistent world generation with `marble-1.1`.<br>• Gaussian Splat (`.spz`) and physics collision (`.glb`) downloads.<br>• In-app inspection via local Three.js 3D viewer.<br>• "Send to Unreal" button for synchronized, one-click level placement. |
| <a href="https://www.tripo3d.ai"><img src="docs/assets/tripo3d.svg" width="40" height="40" alt="Tripo3D"></a> | **[Tripo3D](https://www.tripo3d.ai)** | **Cloud API / Secure Keyring**<br>Full 18-operation surface | • 3D mesh generation from text prompts or reference images.<br>• Visible credit balance & intelligent polygon budgeting.<br>• Automated skeletal rigging & animated action clips.<br>• Direct import as Static Mesh, Skeletal Mesh, and Animation Sequence. |

---

<a name="status"></a>

## 🚧 Status

**v0.10.0** (2026-12-17). **Get your UEFN island ready to publish with the AI** (REQ-146..REQ-160):

- **«Prepare publishing»:** with the island open in UEFN, the app checks Verse, experimental APIs, memory, size, assets and unsaved changes, and says what blocks and how to fix it. It only reads, and it never says the island is ready: that is for the *Publishing Report* and Epic to decide.
- **Real performance:** a guided Spatial Profiler test shows the spikes UEFN hides, with their zone on the map, and leaves the profiler as it was.
- **Island page and images:** the AI writes the page in Spanish and English, and the app crops your screenshots to the exact Creator Portal size without stretching them.
- **Up to date with UEFN 44.10:** «Show me» frames in UEFN the actor that uses the most memory, and the review understands the *Staged* size.
- **Write to the AI while it works** and always see what it is doing.
- **Version control:** Lore, Git or Perforce; save a version from the app and repair Lore if it gets damaged.
- **[User manual in PDF](https://davidbuenov.github.io/dbv-unreal-ai/manual/DBV-Unreal-AI-Manual-ES.pdf)** (Spanish).
- **The toolset stays at 0.9.0:** no need to run "Prepare" again.

**v0.9.0** (2026-12-13). **Up to date with the final UE 5.9, UEFN 44 and the new Epic Games Launcher** (REQ-138..REQ-145):

- **UEFN and your projects show up again** with the new Launcher, and you can choose the UEFN folder or the project by hand.
- **UEFN 44:** the AI writes and compiles Verse on 43 and 44, even though Epic renamed the tools.
- **Final UE 5.9 as the reference:** rebuilt plugin and an app reviewed on it. "Prepare" fixes projects that come from the Preview.
- **Themes and accessibility:** ten themes plus your own, with checked contrast and dialogs you can use from the keyboard.
- **Agents with clear permissions:** each message is sent in the mode that matches your autonomy level.
- **Update the toolset:** it moves to version 0.9.0; in projects already prepared, the diagnosis proposes "Prepare" again.

**v0.8.0** (2026-11-30). **Text-to-animation with Epic's Kimodo** (REQ-132..REQ-137):

- **Generate from a sentence in UE 5.9:** ask the AI "make Manny walk and wave". It writes the text for Kimodo in English, runs it in the background, bakes the animation with its root motion and saves it to the Library as FBX with its metadata. The cycle takes about 10 seconds.
- **Use it in 5.8.4 or 5.9:** "Send to Unreal" or the AI import it onto a skeleton that already exists, chosen by its bones, and move it to another character (a MetaHuman too) with the engine's IK Retargeter.
- **Kimodo in the Project view:** state of the plugins and the token (never its value), the "How to set up Kimodo" guide and "Prepare with Kimodo". In 5.8.4 the app does not let it generate and explains how to do it in 5.9 and import it.
- **"Animations" tab in the Library**, with the text sent and "Copy text" to repeat or vary it.
- **Update the toolset:** it moves to version 0.8.0; in projects already prepared, the diagnosis proposes "Prepare" again.

**v0.7.0** (2026-11-20). **UEFN and Verse** (REQ-122..REQ-131):

- **UEFN in the Project view:** the app finds UEFN, its real version (even when the Launcher lags behind after a patch) and your `.uefnproject` projects, with the one open in the editor first. With UEFN closed, "Open UEFN" starts it through the Epic Games Launcher. The app **never reads UEFN's command line**, which carries your Epic access code.
- **Diagnostics and connection:** 7 UEFN-only checks (installed, open, project, optional Python, MCP server, tools and Verse skill), each with its fix, and "Connect to UEFN". It detects port 8000 being taken even when UEFN says "Running".
- **The AI knows Verse with any model:** its own Verse prompt that puts *Scene Graph* first, `verse_reference` (Epic's Verse skill, downloaded from GitHub and not bundled) and `verse_api_search`, which looks up the real API of your version in the project's digests and never makes up signatures.
- **Edit and compile Verse in a loop:** the AI proposes changes to the `.verse` files under `Content/`; with UEFN open they are written through UEFN itself and the app compiles with `BuildAll`. Each error goes back to the AI as `file:line · code · message`, up to 5 attempts and with your approval on each one. "Compiles" is only said when `BuildAll` returns no errors.
- **Test in a UEFN session:** start the session, push the changes, start and stop the game and read the Verse output with file and line.
- **UEFN recipes and UEFNKit:** four *Scene Graph* recipes (scoring zone, late-joining players, timer, bringing a `.glb` from the Library) and the "UEFN project" card to make a test copy, install an Epic sample or export to share. UEFNKit is downloaded pinned to a reviewed version and its `sha256` is checked before it runs.
- **Fixed: "Prepare" always copies the C++ plugin's source code.** With the Microsoft Store install, the project was left without the `DBVUnrealAICpp` plugin's `Source/`; it now goes along with the DLLs.

**v0.6.2** (2026-11-15). Urgent fix for v0.6.1:

- **Claude Code and Codex start again with Node.js in its default folder:** with Node in `C:\Program Files\nodejs`, v0.6.1 failed to connect with "'C:\Program' is not recognized as an internal or external command". If that happened to you, updating is enough.
- **If your agent (Claude Desktop, Cursor…) cannot find the app after updating,** copy the block from Settings again: see [Use it from other agents](#mcp).

**v0.6.1** (2026-11-15). What's new:

- **Fab on Unreal Engine 5.8.4 (REQ-101..REQ-108, REQ-117):** you ask "I want a car" and the conversation shows each product with its **thumbnail, seller and fab.com link** before installing it. Also from the new **Fab view** in the sidebar, with Catalog and My library tabs. It uses the Fab session you already have in the editor: click the **Fab** button in the Content Browser.
- **Only what you can install:** **free or already owned** products, since nothing is bought from the app, and only those **compatible with your editor version**, checked in the code and not only in the prompt. `glb`, `gltf` and `fbx` are imported into `/Game/Fab/<Title>/` and, if they arrive in pieces, into a Blueprint that assembles them. Unreal packs are downloaded the way Epic does it. **Quixel Megascans**, now free, install in medium quality without choosing a zip. What you install stays as a **reference in the Library**.
- **For machines without our tools (REQ-118..REQ-121):** the app **finds the engine** even when the project says a GUID or a registered name, lets you **choose its folder** if it cannot find it, ships the **C++ plugin already compiled** for 5.8 and 5.9 (Fab and splats without Visual Studio, also in Blueprint-only projects) and explains every step of the Project view with its fix, with a **"Copy diagnostics"** without keys or your user name.

**v0.6.0** (2026-11-14). What's new:

- **Unreal Engine 5.8.4 and 5.9 with the same app and the same plugin (REQ-109..REQ-112, REQ-116):** the app detects the version of the connected editor, warns you if you open a project with another engine, prepares each one its own way, and the AI uses the native 5.9 tools (Blueprints, PIE, capture, console, performance…);
- **What the 5.9 assistant brings, from the app (REQ-113..REQ-115):** **Cursor** and **OpenCode** agents; **autonomy levels** (from *Ask everything* to *Full*; spending credits always asks); an **alert** that flashes and beeps when the AI is waiting for your approval; the **Unreal Canvas tools** (splats, cutouts, annotations, rendering and video); the **editor MCP instructions** and the **Knowledge Base**;
- **Splats without mirroring and a renderer to choose (REQ-18, REQ-114):** World Labs worlds looked flipped left to right with our renderer; not any more. On 5.9 you can load them with Epic's GaussianSplat plugin (Settings › Library); by default, ours, which needs nothing enabled;
- **Fixes:** "os error 17" when connecting an AI in the Microsoft Store version; worlds sent from the window were not placed at their scale; the 5.9 toolset list was cut and showed toolsets that did not exist.

**v0.5.1** (2026-11-12). What's new:

- **Dresses with real cloth (REQ-87..REQ-89):** "Send to Unreal" or `unreal_dress_metahuman` with a Tripo dress fit it to the MetaHuman's body (fitted bodice, sleeves on the arms, none of the model's caps), orient it by its silhouette and set up Chaos Cloth: the bodice follows the body and the skirt moves freely. Validation actually measures the clearance and only says `ok` when nothing passes through the skin. If a dress comes out turned, the AI can retry with `flip_orientation`;
- **Save an already fitted garment to the Library (REQ-100)** and put it on another character of the same build without re-fitting it;
- **The "tailor" for shirts and pants (REQ-98):** it bends the Tripo garment onto the body while keeping its mesh, UVs and material;
- **Dressing pipeline fixes:** skirts and dresses could not be equipped, a failure could delete earlier garments and some failures returned success. Skirts are still set up without fitting.

**v0.5.0** (2026-11-10). What's new:

- **Black box: debug what happens while you play (REQ-91..REQ-97):** the **⏺ Black box** button next to "Playtest" records the game **without touching the project** (your character, the camera, specific objects, Blueprint variables, FPS and events such as pause or movement mode), lets you **mark moments with a key inside the game (F10)** and, when you finish, the AI analyses with data and answers as "what you noticed / what the data says / conclusion". Before trusting it, `gaps` checks whether the measurement itself is reliable (low FPS, hitches, unmeasured stretches). A recording panel with "Mark moment" and "Finish", ten `session_*` tools also for agents over MCP and 50 sessions in a row checked with nothing left hooked. While recording it removes "Use less CPU when in background" so the editor does not slow down when it loses focus. Guide in [`docs/IA.en.md`](./docs/IA.en.md);
- **Dress a MetaHuman from the app (REQ-83..REQ-89):** a deterministic tool instead of invented code, choosing who gets dressed, five garment types (`top`, `pants`, `skirt`, `dress`, `shoes`), a safe copy of the character, clean skin, Chaos Cloth for skirts and dresses and validation with captures. **Tight shirts and trousers are experimental** (the shell measures well but does not always look good); skirts, dresses and loose garments work better;
- **`unreal_playtest` now starts Play on UE 5.8.2 (REQ-82):** it sent an argument the engine rejects; it now also collects the log;
- **Security:** the name of a black-box session cannot escape its folder, and a plan cannot ask to record forever.

**Left for v0.5.1:** the VR headset with marking from the controller, isolating a system to test it and comparing two recordings, the graphics memory report and the mark key setting in Settings.

**v0.4.1** (2026-11-07). Live ElevenLabs balance, advanced local audio controls with game presets and negative prompt, plugins isolated as "Editor only" to package games for Android and Meta Quest, and resilience of the Claude Code adapter on Windows.

**v0.4.0** (2026-11-04). Sound effects (SFX) with a local microservice (Stable Audio Open), ElevenLabs and Freesound, audio import into Unreal, "📷 Capture viewport" so the AI sees the editor, customisable copyright and MCP port auto-detection.

**v0.3.1** (2026-11-03). What's new:

- **Each conversation with an agent, isolated (REQ-67):** creating, switching or deleting a conversation opens a clean agent session, so a new conversation no longer carries over another one's context or spends its quota. The model you see selected is the one actually used (an agent could previously fall back to the one in its global settings) and the token counter belongs to each conversation;
- **Paste and drop images (REQ-68):** `Ctrl+V` with a screenshot, or drag images and text documents into the conversation; they show a thumbnail, the AI sees them (if the model has vision) and can use them with Tripo;
- **The AI also edits `.md` files (REQ-22):** `README.md` and the other `.md` files at the root of the Unreal project, and the documentation in `dbv-unreal-ai/docs/` and `docs/` (Typst manuals too), with the same diff you review before anything is written;
- **Standard DBV header (REQ-69):** every file of the app and the C++ plugin carries it, and the AI adds it to the new files it creates in your project;
- **World Labs worlds are not lost (REQ-70):** if you close the app with a world half-done, it resumes and downloads when you open it again.

**v0.3.0** (2026-11-01). What's new:

- **GPU Gaussian Splatting, our own, with no third-party plugins (REQ-61..REQ-63):** 10-million-splat scenes with view-dependent color (spherical harmonics), no flicker in Play and around 70 fps;
- **Walkable World Labs worlds (REQ-18):** at metric scale, with the ground at Z = 0, aligned collision and the `PlayerStart` on the terrain;
- **The AI edits and compiles the project code (REQ-22):** it proposes changes in `Source/`, `Content/Python/` and `Config/*.ini` as diffs you review; once accepted it compiles with Live Coding or, if headers change, asks you to close the editor, compiles with UnrealBuildTool and reopens it; errors go back to the AI;
- **Simplified Chinese (REQ-64):** interface, help and conversation in 中文, besides Spanish and English;
- **Offline Unreal guides (REQ-25):** with a local copy of the guides (Settings → Knowledge), the AI searches them offline and cites the URL of each fragment;
- **Guided recipes (REQ-23):** "📋 Recipes" in the conversation: test level, Tripo character with animations, walk through a World Labs world and Convai MetaHuman; the AI does them step by step and checks the result in the editor at the end; agents see them as Agent Skills;
- **"Improve with AI" in Generate (REQ-66):** turns a short idea ("pretty city") into a detailed prompt for Tripo or World Labs, spending no credits until you press Generate; and each tab shows its service logo (REQ-65);
- **Fewer approvals and much less context with agents (REQ-12, REQ-51):** queries need no approval and tool results weigh less than half;
- **Convai and level zones (REQ-55..REQ-59):** talking characters with voice set up from the conversation, and named places in the level so the AI knows where to put things;
- **World Labs with its own account (REQ-18):** its own key, credit cap and balance, also for agents (`worldlabs_balance`).

**v0.2.3** (2026-10-29). The AI connection and its guide are now the same as in every DBV app ([`dbv-tauri-starter`](https://github.com/davidbuenov/dbv-tauri-starter), where they were tested agent by agent):

- **Every subscription agent works (REQ-49):** Google Antigravity through its official `agy_acp_server` and sign-in with your Google account, Codex with the current adapter (no more "Internal error"), GitHub Copilot telling its CLI apart from the VS Code launcher, and Claude Code;
- **Full AI guide inside the app (REQ-48):** in `F1` → *AI Guide* and from "Connect an AI", offline and with a *Copy* button for every install command; it is the same as [`docs/IA.en.md`](./docs/IA.en.md).

<p align="center"><img src="docs/assets/demoseleccionIA.gif" alt="Connecting an AI in DBV Unreal AI: detection, subscription agents and choice of model and reasoning" width="820"></p>

**v0.2.1** (2026-10-28). Minor release focused on usability, transparent AI connectivity, built-in help, and store preparation:

- **Clear tripartite AI classification (REQ-43):** three distinct categories (Local AIs 100% offline, Subscription AIs via CLI agents, and Cloud AIs with API key) with live reactive status badges (`✓ Active` / `✓ Connected`);
- **Official Google Antigravity CLI support (REQ-44):** integrated `agy` agent support for Google One and Gemini Advanced subscriptions without API keys;
- **Integrated Help Center (REQ-46):** instant help via the header (?) button or global **`F1`** shortcut, featuring Unreal Engine 5.8 setup guides, AI comparison tables, and shortcuts;
- **Redesigned "About" dialog (REQ-45):** platform telemetry, project links, and environment diagnostics matching DBV Typst Editor aesthetics;
- **Microsoft Store packaging:** complete MSIX configuration with `@choochmeque/tauri-windows-bundle` and anti-placeholder asset verification;
- **Photorealistic world generation with World Labs Marble (REQ-18):** generation from text or image (`marble-1.1`), credit estimation, automatic download of `.spz` Gaussian splats, `.glb` physical collider meshes, and scale metadata into the library;
- **Native C++ 3D Gaussian Splatting component (REQ-41, REQ-42):** `DBVUnrealAICpp` module with `UDbvGaussianSplatComponent` and synchronized placement of `.spz` splats and collision meshes into the level via "Send to Unreal";
- **One-click assistant turn undo (REQ-40):** «↩️ Undo this turn» button in conversation rolling back editor transactions in Unreal Engine via Slate post-tick callback;
- **Multiple Unreal Engine instances (REQ-07):** concurrent editor detection across ports (8000, 8001…) with identity verification and dynamic project switcher;
- **Interactive character rig attachment in animations (REQ-16, REQ-31):** 3D viewer binds animation clip tracks in real time to any library character rig;
- **Persistent project memory and interactive planning (REQ-34..REQ-37):** management of `dbv-unreal-ai/memory.md` and `task.md` with in-editor done criteria verification and interactive Plan view;
- **Viewport visual capture (REQ-13):** `unreal_capture_viewport` for multimodal models with metric grid and nearby actor labels;
- **Live verified Tripo integration (REQ-15, REQ-16):** models, rigs and animations tested against the real Tripo API and imported into the editor as Skeletal Mesh and Animation Sequence;
- MCP connection with the editor, project readiness check and preparation with diff and "Revert";
- conversation with local, cloud or subscription AIs with explicit approval for modifications and proactive Python validation;
- own MCP server (`dbv-unreal-ai --mcp`) to use all tools from external agents.

Roadmap in [`SPECIFICATIONS.md`](./dbv-specs-ops/docs/SPECIFICATIONS.md).

---

<a name="how"></a>

## 🧭 How it works

1. **Project.** The app detects the open Unreal editors and connects by itself to the editor MCP server (`127.0.0.1:8000/mcp`). If the project is missing something, the readiness check says what, item by item.
2. **Prepare.** "Prepare project…" shows the diff of every file before touching it and saves a backup: it enables the `ModelContextProtocol`, `ToolsetRegistry`, `PythonScriptPlugin`, `EditorToolset`, `AutomationTestToolset` and `SlateInspectorToolset` plugins, turns on the MCP server auto start and installs the **DBV Unreal AI toolset** (a content-only Python plugin: nothing to compile). With the editor closed; once reopened, it is connected.
3. **Conversation.** The AI discovers the editor tools (more than 280 in a prepared project), queries the scene and acts. Queries run directly; anything that modifies the project shows up in a card with the full detail and waits for your "Allow". Python is first validated against the real API of your engine version: if it uses something missing or deprecated, the AI fixes it without bothering you. Everything is kept in the action log (exportable to Markdown).
4. **Generate.** Describe an object or choose a reference image, ask for 1 to 4 variants and accept the cost: the card gives the total from Tripo's price list and shows exactly what is sent. Every job has its console and progress; the model is downloaded into the library.
5. **Library.** Each asset says what it is and where it comes from. A model can be **rigged**, a rig can be **animated** (up to 5 animations at once) and everything can be viewed in 3D. "Send to Unreal" imports it into `/Game/DBV/Generated` with its material and texture and places it in front of the camera, in the `DBV/Generated` Outliner folder; a character arrives as a moving Skeletal Mesh. You can import your own models and choose where the library lives.

---

<a name="animations"></a>

## 🎬 Animations from text (Kimodo)

Ask for "make Manny walk forward and wave" and the AI generates the animation with **Epic's Kimodo**, which ships as an experimental plugin in **Unreal Engine 5.9**. The animation is saved to the Library as FBX and used in any **5.8.4 or 5.9** project: 5.8.4 does not generate, it imports. The app picks the skeleton that fits and, when needed, takes it to another character (for example from Manny to a MetaHuman) with the engine's IK Retargeter.

**Generate in 5.9, use in 5.8.4** (recommended if your project is on 5.8.4):

1. Open a **5.9** project prepared with Kimodo and ask the AI for the animation (or make it in Sequencer).
2. The app saves it on its own to the **Library**, "Animations" tab, as FBX with its data (text, seed, skeleton, frames…).
3. Open your **5.8.4** project and click **"Send to Unreal"** on that animation, or ask the AI to import it. If no skeleton fits, the app takes it to your character with the IK Retargeter.

In 5.8.4 the app does not let anyone generate: if the AI tries another way, the call never reaches the editor and the AI explains these steps to you.

**How to set up Kimodo** (once; the Project view guides you and checks each step):

1. **Request access to Llama 3.** Signed in to huggingface.co, open [Meta-Llama-3-8B-Instruct](https://huggingface.co/meta-llama/Meta-Llama-3-8B-Instruct), fill in Meta's license form and submit it. Also open [Kimodo-SOMA-RP-v1.1](https://huggingface.co/nvidia/Kimodo-SOMA-RP-v1.1) and accept NVIDIA's license if asked. The request stays **PENDING** in [your requests](https://huggingface.co/settings/gated-repos) until Meta approves it, which can take minutes to hours.
2. **Create a token** of type **Read** in [Hugging Face → Tokens](https://huggingface.co/settings/tokens). If it is *Fine-grained*, tick "Read access to contents of all public gated repos you can access".
3. **Give it to Kimodo:** *Edit → Editor Preferences → Plugins → Kimodo → Hugging Face Token*. If you already ran `huggingface-cli login` with the same account, you can leave it empty. **The app never asks for the token or stores it.**
4. **The first time takes a while:** about 17.5 GB of text encoder is downloaded. In our test it took about 13 minutes. After that, each animation takes about 10 s and the model uses just over 1 GB of video memory (RTX 4070 Ti, 12 GB).

Weight licenses: [NVIDIA Open Model License](https://www.nvidia.com/en-us/agreements/enterprise-software/nvidia-open-model-license/) and Meta's Llama 3 license. Epic's plugin downloads them with your account; the app neither includes nor redistributes them.

---

<a name="accessibility"></a>

## ♿ Accessibility

We review the app and the website using WCAG 2.2, level AA, as the reference:

- **Contrast:** the 10 built-in themes, including a high-contrast one, keep at least 4.5:1 in text, notices and buttons. A test checks it on every change.
- **Keyboard:** focus is always visible, and dialogs take it when they open and return it when they close.
- **Screen readers:** icon buttons have names and AI replies are announced.
- **Less motion:** the system setting that reduces animations is respected.

The v0.10.0 review passed axe-core with no failures, including the new «Prepare publishing» view, but an automated checker cannot catch everything. If something gets in your way, [tell us](https://github.com/davidbuenov/dbv-unreal-ai/issues).

<a name="requirements"></a>

## 🧰 Requirements

- **Unreal Engine 5.9** (the reference version) or **5.8.4**, which is still supported but no longer gets new features. Installed with the Epic Games Launcher or built from source.
- Optional, to generate animations from text: **5.9** with Epic's Kimodo and AnimGenOffline plugins and a [Hugging Face](https://huggingface.co) Read token with access to Llama 3 (see "How to set up Kimodo").
- Optional: **UEFN** (Unreal Editor for Fortnite) on Windows, with its MCP server turned on in *Edit → Editor Preferences → Agentic Workflows → Model Context Protocol*.
- For development (not needed to use the [Releases](#install) installers): [Rust](https://rustup.rs) (stable), Node.js 20+ and the Tauri v2 system dependencies (WebView2 on Windows, WebKitGTK on Linux). Python 3.10+ for the toolset tests.
- Optional: an AI (Ollama/LM Studio, an API key or a subscription agent) and a [Tripo](https://www.tripo3d.ai) API key to generate models. Keys are stored in the system credential store, never in files.

---

<a name="usage"></a>

## 🧑‍💻 For developers

To run the app from source (if you only want to use it, the [installer](#install) is easier):

```bash
npm install
npm run tauri dev
```

Installers (in `src-tauri/target/release/bundle/`):

```bash
npm run tauri build
```

Pushing a `vX.Y.Z` tag makes GitHub Actions build macOS (universal) and Linux and attach them to a draft Release, which is published by hand. The Windows package is built locally with `npm run tauri:windows:build` and submitted to the Microsoft Store.

---

Which AI to connect (local, with an API key or your subscription) and what each one needs: see the guide [`docs/IA.en.md`](./docs/IA.en.md).

For everything else, the **[user manual (PDF, in Spanish for now)](https://davidbuenov.github.io/dbv-unreal-ai/manual/DBV-Unreal-AI-Manual-ES.pdf)**; its sources are in [`docs/manual/`](./docs/manual/README.md).

---

<a name="mcp"></a>

## 🔌 Use it from other agents (MCP)

The executable itself is a stdio MCP server (no network port). In Claude Code, Cursor or Gemini CLI:

```json
{
  "mcpServers": {
    "dbv-unreal-ai": { "command": "<path>/dbv-unreal-ai", "args": ["--mcp", "--port", "8000"] }
  }
}
```

The **Settings** view gives you this block with the exact path. It offers the bridge to the editor (with Python validation), the library (list, import, rename, "Send to Unreal") and **the whole Tripo API**: `generate_3d_model`, `image_to_3d_model`, `rig_model`, `animate_model`, `tripo_run` (any other operation), `tripo_operations` (catalogue with prices), `tripo_balance` and `generation_jobs`. Anything that costs credits requires `confirm_cost: true` after telling the user the price; jobs run in the background and the app shows their progress.

**If the agent stops finding the app after you update it** (for example, Claude Desktop says the executable does not exist), its configuration holds the path of the previous install. The app does not write other programs' configuration: copy the block from **Settings** again and replace the old one.

---

<a name="tests"></a>

## 🧪 Tests

```bash
npm run test:all     # Rust + Vitest + Python toolset + linter
npm run test:e2e     # UI in headless Edge (the WebView2 engine), with a simulated backend
```

Against a real open editor (read-only): `DBV_UNREAL_MCP_PORT=8000 cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored en_vivo`.

---

<a name="structure"></a>

## 📂 Project structure

```text
/
├── src/                     # UI (bundler-free HTML/CSS/JS)
│   ├── app/                 #   views: Project, Generate, Library, Settings, action log
│   ├── unreal/              #   Unreal tools for the AI, permissions, approval card, sending
│   ├── generation/          #   generation and library tools for the AI
│   └── ai/                  #   three-tier AI assistant (from dbv-tauri-starter)
├── src-tauri/src/           # Rust backend
│   ├── unreal/              #   discovery, editor MCP client, preparation
│   ├── generation/          #   Tripo v3 client and generation jobs
│   ├── library/             #   local asset library
│   ├── mcp_server.rs        #   own MCP server (--mcp)
│   └── ai/                  #   providers, ACP, system keychain
├── unreal-plugin/           # Toolset installed into the project (Python; C++ template)
├── tests/                   # Vitest, Python toolset tests and real editor responses
├── scripts/e2e/             # UI test bench
└── dbv-specs-ops/           # Specifications, architecture, task.md and memory.md
```

---

<a name="changelog"></a>

## 📋 Changelog

See [CHANGELOG.en.md](./CHANGELOG.en.md).

Each version's release notes are in two files, [`dbv-specs-ops/releases/vX.Y.Z.en.md`](./dbv-specs-ops/releases/) (English) and `vX.Y.Z.md` (Spanish), and the GitHub Release carries both.

---

<a name="thanks"></a>

## 🙏 Acknowledgements

- **Victor Osuna**, for testing: he tried v0.6.1 as soon as it reached the Microsoft Store and found the two problems that v0.6.2 solves.
- **Rafael Rodríguez Camero**, for the contribution to v0.9.0: being able to choose the Fortnite/UEFN folder or the `.uefnproject` by hand when the app cannot find them.
- **Epic Games**, for Magnus Enebakk's [Verse skill](https://github.com/magnusenebakk-epic/verse-skill) and for [UEFNKit](https://github.com/magnusenebakk-epic/UEFNKit): the app downloads them from their repositories and does not bundle them.
- **Epic Games**, for Kimodo and the AnimGenOffline plugin in UE 5.9, which the app uses from the editor itself to generate animations from text.

---

<a name="support"></a>

## ☕ Did this app save you hours of work?

This app is and will always remain **100% free and open source**. If you found it useful, you help a ton by leaving a **⭐ star on GitHub** or sharing it with someone who could use it.

And if you feel you've found the AI copilot of your life for Unreal Engine, it's saving you hours of work, you can't wait to thank the developer… and simply can't resist clicking it 😄:

[![Donate with PayPal](https://img.shields.io/badge/Donate-PayPal-00457C?style=flat&logo=paypal&logoColor=white)](https://www.paypal.com/donate?hosted_button_id=J5DXQN5VCBTVE)

---

<a name="license"></a>

## 📄 License

MIT — see [LICENSE](./LICENSE).

Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona

---

> 🛠️ Built with **[dbv-specs-ops](https://github.com/davidbuenov/dbv-specs-ops)** — the SDD framework for AI-assisted development.
> Created by [David Bueno Vallejo](https://github.com/davidbuenov) — free and open source.
