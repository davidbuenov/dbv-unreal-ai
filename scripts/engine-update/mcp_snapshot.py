# =============================================================================
# DBV Unreal AI — Foto y comparación del MCP del editor tras una actualización
# Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
# Licensed under the MIT License. See LICENSE for details.
# Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
# =============================================================================
#
# Protocolo de actualización (dbv-specs-ops/docs/UPDATE_PROTOCOL.md), pasos 2 y 3.
#
#   python -I scripts/engine-update/mcp_snapshot.py snapshot <salida.json> [--port 8000]
#       Solo lee: initialize, tools/list, list_toolsets y describe_toolsets de TODOS los toolsets, con esquemas.
#       Guarda una foto compacta: por herramienta, parámetros (tipo, enum), obligatorios, modo de acceso,
#       claves de la respuesta y descripción.
#   python -I scripts/engine-update/mcp_snapshot.py baseline <carpeta de fixtures> <salida.json>
#       Una foto a partir de las respuestas ya grabadas (list_toolsets + los describe_toolsets que haya).
#   python -I scripts/engine-update/mcp_snapshot.py diff <antes.json> <después.json> [--repo .] [--out informe.md]
#       Informe en Markdown: lo que USA la app (buscado en el código) y ha desaparecido o cambiado va primero.
#
# Solo biblioteca estándar. No envía nada fuera de 127.0.0.1.

import argparse
import json
import re
import sys
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

CODE_GLOBS = ("src-tauri/src/**/*.rs", "src/**/*.js", "plugin/**/*.py", "scripts/eval/*.mjs")
TOOLSET_LINE = re.compile(r"^- ([A-Za-z0-9_]+\.[A-Za-z0-9_]+):", re.M)


# ─── Cliente MCP mínimo (Streamable HTTP) ──────────────────────────────────────────────
class Client:
    def __init__(self, port):
        self.url = f"http://127.0.0.1:{port}/mcp"
        self.session = None
        self.next_id = 1

    def post(self, body, timeout=180):
        headers = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"}
        if self.session:
            headers["Mcp-Session-Id"] = self.session
        request = urllib.request.Request(self.url, data=json.dumps(body).encode(), headers=headers, method="POST")
        with urllib.request.urlopen(request, timeout=timeout) as response:
            self.session = response.headers.get("Mcp-Session-Id") or self.session
            raw = response.read().decode("utf-8")
            kind = response.headers.get("Content-Type", "")
        if "text/event-stream" in kind:
            lines = [line[5:].strip() for line in raw.splitlines() if line.startswith("data:")]
            raw = lines[-1] if lines else "{}"
        return json.loads(raw) if raw.strip() else {}

    def request(self, method, params, timeout=180):
        body = {"jsonrpc": "2.0", "id": self.next_id, "method": method, "params": params}
        self.next_id += 1
        return self.post(body, timeout).get("result", {})

    def tool(self, name, arguments):
        result = self.request("tools/call", {"name": name, "arguments": arguments})
        return "".join(part.get("text", "") for part in result.get("content", []) if part.get("type") == "text")


# ─── Foto compacta ───────────────────────────────────────────────────────────────────
def param_of(schema):
    """Tipo de un parámetro en una palabra (con su enum si lo tiene)."""
    kind = schema.get("type") or ("ref" if "$ref" in schema else "any")
    if isinstance(kind, list):
        kind = "|".join(kind)
    if "enum" in schema:
        kind += "{" + ",".join(map(str, schema["enum"])) + "}"
    return kind


def tool_of(spec):
    schema = spec.get("inputSchema") or {}
    output = (spec.get("outputSchema") or {}).get("properties", {}).get("returnValue", {})
    return {
        "description": (spec.get("description") or "").strip(),
        "params": {name: param_of(value) for name, value in sorted((schema.get("properties") or {}).items())},
        "required": sorted(schema.get("required") or []),
        "access": (spec.get("annotations") or {}).get("accessMode", ""),
        "returns": sorted((output.get("properties") or {}).keys()),
    }


def toolsets_from_describe(text):
    """De la respuesta de describe_toolsets (JSON en texto) a {toolset: {description, tools}}."""
    found = {}
    try:
        data = json.loads(text)
    except ValueError:
        data = {}
    for name, toolset in (data.get("toolsets") or {}).items():
        tools = {}
        for spec in toolset.get("tools") or []:
            short = spec.get("name", "").split(".")[-1]
            tools[short] = tool_of(spec)
        found[name] = {"description": (toolset.get("description") or "").strip(), "version": toolset.get("version", ""), "tools": tools}
    return found


def snapshot(port):
    client = Client(port)
    init = client.request("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "dbv-update-snapshot", "version": "1"}})
    client.post({"jsonrpc": "2.0", "method": "notifications/initialized"})
    meta_tools = sorted(t.get("name", "") for t in client.request("tools/list", {}).get("tools", []))
    names = TOOLSET_LINE.findall(client.tool("list_toolsets", {}))
    plural = "describe_toolsets" in meta_tools
    toolsets, failures = {}, {}
    for name in names:
        try:
            text = client.tool("describe_toolsets", {"toolset_names": [name], "include_schemas": True}) if plural else client.tool("describe_toolset", {"toolset": name})
            described = toolsets_from_describe(text)
            toolsets[name] = described.get(name) or {"description": "", "version": "", "tools": {}, "unparsed": text[:400]}
        except Exception as error:  # una falla no para la foto: se anota
            failures[name] = str(error)
        print(f"  {len(toolsets) + len(failures)}/{len(names)} {name}", file=sys.stderr)
    return {
        "recordedAt": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "server": init.get("serverInfo", {}),
        "branch": (init.get("_meta") or {}),
        "protocolVersion": init.get("protocolVersion", ""),
        "metaTools": meta_tools,
        "toolsetNames": names,
        "toolsets": toolsets,
        "failures": failures,
    }


def baseline(folder):
    folder = Path(folder)
    read = lambda name: json.loads((folder / name).read_text(encoding="utf-8")).get("result", {})
    text_of = lambda result: "".join(p.get("text", "") for p in result.get("content", []) if p.get("type") == "text")
    init = read("initialize.response.json") if (folder / "initialize.response.json").exists() else {}
    meta = sorted(t.get("name", "") for t in read("tools_list.response.json").get("tools", [])) if (folder / "tools_list.response.json").exists() else []
    names = TOOLSET_LINE.findall(text_of(read("list_toolsets.response.json")))
    toolsets = {}
    for file in sorted(folder.glob("describe_toolsets.*.response.json")):
        toolsets.update(toolsets_from_describe(text_of(read(file.name))))
    return {"recordedAt": "fixtures", "server": init.get("serverInfo", {}), "branch": init.get("_meta") or {}, "protocolVersion": init.get("protocolVersion", ""), "metaTools": meta, "toolsetNames": names, "toolsets": toolsets, "failures": {}, "partial": True}


# ─── Comparación ─────────────────────────────────────────────────────────────────────
def code_text(repo):
    root = Path(repo)
    chunks = []
    for pattern in CODE_GLOBS:
        for file in root.glob(pattern):
            if file.is_file():
                chunks.append(file.read_text(encoding="utf-8", errors="ignore"))
    return "\n".join(chunks)


def used(code, *names):
    """¿Aparece alguno de los nombres entre comillas (o tras un punto) en el código?"""
    return any(re.search(r"[\"'.]" + re.escape(n) + r"[\"'\s,)]", code) for n in names if n)


def branch_of(shot):
    """La rama del motor (`//Fortnite/Release-44.00`) del `_meta` de initialize, si la trae."""
    instance = (shot.get("branch") or {}).get("com.epicgames.unrealengine/instance") or {}
    return instance.get("engineBranch", "?")


def diff(before, after, repo):
    code = code_text(repo)
    critical, changes, new, notes = [], [], [], []
    old_names, new_names = set(before["toolsetNames"]), set(after["toolsetNames"])
    for name in sorted(old_names - new_names):
        short = name.split(".")[-1]
        (critical if used(code, name, short) else changes).append(f"Toolset **desaparecido**: `{name}`" + (" — **lo usa la app**" if used(code, name, short) else ""))
    for name in sorted(new_names - old_names):
        tools = ", ".join(sorted(after["toolsets"].get(name, {}).get("tools", {}))) or "sin describir"
        new.append(f"Toolset nuevo: `{name}` — {tools}")
    for name in sorted(old_names & new_names):
        old_set, new_set = before["toolsets"].get(name), after["toolsets"].get(name)
        if not old_set or not new_set:
            continue  # la foto de antes no lo describió (foto parcial)
        short = name.split(".")[-1]
        toolset_used = used(code, name, short)
        for tool in sorted(set(old_set["tools"]) - set(new_set["tools"])):
            line = f"`{name}.{tool}` **desaparecida**"
            (critical if toolset_used and used(code, tool) else changes).append(line + (" — **la usa la app**" if toolset_used and used(code, tool) else ""))
        for tool in sorted(set(new_set["tools"]) - set(old_set["tools"])):
            new.append(f"Herramienta nueva: `{name}.{tool}` ({new_set['tools'][tool]['access'] or 'sin modo'}) — {new_set['tools'][tool]['description'].splitlines()[0][:160] if new_set['tools'][tool]['description'] else ''}")
        for tool in sorted(set(old_set["tools"]) & set(new_set["tools"])):
            a, b = old_set["tools"][tool], new_set["tools"][tool]
            found = []
            for param in sorted(set(a["params"]) - set(b["params"])):
                found.append(f"parámetro `{param}` quitado")
            for param in sorted(set(b["params"]) - set(a["params"])):
                found.append(f"parámetro `{param}` nuevo" + (" **y obligatorio**" if param in b["required"] else ""))
            for param in sorted(set(a["params"]) & set(b["params"])):
                if a["params"][param] != b["params"][param]:
                    found.append(f"`{param}`: {a['params'][param]} → {b['params'][param]}")
            if a["required"] != b["required"]:
                found.append(f"obligatorios {a['required']} → {b['required']}")
            if a["access"] != b["access"]:
                found.append(f"acceso {a['access'] or '—'} → {b['access'] or '—'}")
            gone = [k for k in a["returns"] if k not in b["returns"]]
            added = [k for k in b["returns"] if k not in a["returns"]]
            if gone:
                found.append(f"respuesta: quitado {gone}")
            if added:
                found.append(f"respuesta: campos nuevos {added}")
            if found:
                line = f"`{name}.{tool}`: " + "; ".join(found)
                # Un campo nuevo en la respuesta o un parámetro opcional nuevo no rompen nada.
                breaking = any(("quitado" in f) or ("obligatorio" in f) or ("→" in f and "acceso" not in f) for f in found)
                (critical if breaking and toolset_used and used(code, tool) else changes).append(line + (" — **la usa la app**" if toolset_used and used(code, tool) else ""))
            elif a["description"] != b["description"]:
                notes.append(f"`{name}.{tool}`: descripción cambiada")
    if before["metaTools"] != after["metaTools"]:
        critical.append(f"Metaherramientas: {before['metaTools']} → {after['metaTools']}")
    lines = [
        f"# Cambios del MCP del editor",
        "",
        f"- Antes: `{before.get('server', {}).get('version', '?')}` ({before.get('recordedAt')}){' — foto parcial (solo lo grabado)' if before.get('partial') else ''}",
        f"- Después: `{after.get('server', {}).get('version', '?')}` ({after.get('recordedAt')}), {len(after['toolsetNames'])} toolsets",
        f"- Rama: `{branch_of(before)}` → `{branch_of(after)}`",
        "",
        "## Crítico: lo usa la app y ha cambiado o desaparecido",
        *(f"- {c}" for c in critical or ["Nada."]),
        "",
        "## Otros cambios en lo que ya existía",
        *(f"- {c}" for c in changes or ["Nada."]),
        "",
        "## Nuevo (candidatos a especificar)",
        *(f"- {c}" for c in new or ["Nada."]),
        "",
        "## Solo descripciones",
        *(f"- {c}" for c in notes or ["Nada."]),
    ]
    if after.get("failures"):
        lines += ["", "## No se pudieron describir", *(f"- `{k}`: {v}" for k, v in after["failures"].items())]
    return "\n".join(lines) + "\n", len(critical)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    shot = sub.add_parser("snapshot")
    shot.add_argument("out")
    shot.add_argument("--port", type=int, default=8000)
    base = sub.add_parser("baseline")
    base.add_argument("folder")
    base.add_argument("out")
    compare = sub.add_parser("diff")
    compare.add_argument("before")
    compare.add_argument("after")
    compare.add_argument("--repo", default=".")
    compare.add_argument("--out")
    args = parser.parse_args()
    code = 0
    if args.command in ("snapshot", "baseline"):
        data = snapshot(args.port) if args.command == "snapshot" else baseline(args.folder)
        Path(args.out).parent.mkdir(parents=True, exist_ok=True)
        Path(args.out).write_text(json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True) + "\n", encoding="utf-8")
        print(f"{len(data['toolsetNames'])} toolsets, {sum(len(t['tools']) for t in data['toolsets'].values())} herramientas descritas -> {args.out}")
    else:
        load = lambda p: json.loads(Path(p).read_text(encoding="utf-8"))
        report, critical = diff(load(args.before), load(args.after), args.repo)
        if args.out:
            Path(args.out).write_text(report, encoding="utf-8")
        print(report)
        code = 1 if critical else 0
    sys.exit(code)


if __name__ == "__main__":
    main()
