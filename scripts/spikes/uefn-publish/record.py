# =============================================================================
# DBV Unreal AI — Grabador de respuestas del MCP de UEFN para la publicación (S193)
# Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
# Licensed under the MIT License. See LICENSE for details.
# Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
# =============================================================================
#
# @spec REQ-152, REQ-153, REQ-157 (P-43, P-44)
#
# Uso: python -I record.py <carpeta_salida> describe
#      python -I record.py <carpeta_salida> call <Toolset> <Tool> '<json args>' <nombre>
# Guarda la respuesta JSON-RPC tal cual: anonimizar antes de copiarla a tests/fixtures.
# Solo se usa con herramientas de lectura en el proyecto del usuario.

import json
import sys
import urllib.request
from pathlib import Path

URL = "http://127.0.0.1:8000/mcp"
TOOLSETS = [
    "ValkyrieEditor.ValkyrieProjectSize",
    "ValkyrieFortniteToolset.MemoryCalculationToolset",
    "SpatialProfilerToolset.ProfilerToolset",
    "EditorToolset.AssetToolset",
    "SceneCaptureToolset.SceneCaptureToolset",
]


class Client:
    def __init__(self):
        self.session = None
        self.next_id = 1

    def post(self, body, timeout=120):
        headers = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"}
        if self.session:
            headers["Mcp-Session-Id"] = self.session
        request = urllib.request.Request(URL, data=json.dumps(body).encode(), headers=headers, method="POST")
        with urllib.request.urlopen(request, timeout=timeout) as response:
            self.session = response.headers.get("Mcp-Session-Id") or self.session
            raw = response.read().decode("utf-8")
            kind = response.headers.get("Content-Type", "")
        if "text/event-stream" in kind:
            lines = [line[5:].strip() for line in raw.splitlines() if line.startswith("data:")]
            raw = lines[-1] if lines else "{}"
        return json.loads(raw) if raw.strip() else {}

    def request(self, method, params, timeout=120):
        body = {"jsonrpc": "2.0", "id": self.next_id, "method": method, "params": params}
        self.next_id += 1
        return self.post(body, timeout)

    def start(self):
        self.request("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "dbv-record", "version": "0"}})
        self.post({"jsonrpc": "2.0", "method": "notifications/initialized"})


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    client = Client()
    client.start()
    if sys.argv[2] == "describe":
        for name in TOOLSETS:
            result = client.request("tools/call", {"name": "describe_toolsets", "arguments": {"toolset_names": [name], "include_schemas": True}})
            (out / f"describe_toolsets.{name}.response.json").write_text(json.dumps(result, indent=2, ensure_ascii=False), encoding="utf-8")
            print("ok", name)
    else:
        toolset, tool, args, label = sys.argv[3], sys.argv[4], json.loads(sys.argv[5]), sys.argv[6]
        result = client.request("tools/call", {"name": "call_tool", "arguments": {"toolset_name": toolset, "tool_name": tool, "arguments": args}}, timeout=600)
        short = toolset.split(".")[-1]
        (out / f"call_tool.{short}.{tool}.{label}.response.json").write_text(json.dumps(result, indent=2, ensure_ascii=False), encoding="utf-8")
        print(json.dumps(result, ensure_ascii=False)[:3000])


if __name__ == "__main__":
    main()
