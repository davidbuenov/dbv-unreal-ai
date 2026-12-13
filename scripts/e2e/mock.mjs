// =============================================================================
// DBV Unreal AI — Backend simulado de los bancos de interfaz
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// Las respuestas de Rust que necesitan las vistas, y un editor y un modelo de mentira.

export const PROJECT = 'D:/Unreal/DBVMCPFirst/DBVMCPFirst.uproject';
export const DBV = 'PythonTypes.DBVUnrealAIToolset_0x3D7D6EDD';
const uproject = { path: PROJECT, name: 'DBVMCPFirst', engineAssociation: '5.8', modules: ['DBVMCPFirst'], plugins: [], hasCpp: true };
const mcp = { port: 8000, path: '/mcp', autoStart: true };
export const connection = { id: 'c1', name: 'Ollama · qwen3:8b', provider: 'ollama', baseUrl: 'http://localhost:11434', model: 'qwen3:8b', hasKey: false, contextTokens: 8192, supportsTools: true, supportsImages: false };
const entry = { id: 'linterna-1', name: 'Linterna', provider: 'tripo', kind: 'model', prompt: 'lantern', parameters: {}, taskId: 't', createdAt: 1761300000, credits: 30, files: ['model.glb'], thumbnail: null, sentTo: [] };

export function extra(connections, hasKey = false) {
  return JSON.stringify({
    ai_connections: { connections, active: connections[0]?.id ?? null, showAi: true },
    ai_providers: [{ provider: 'ollama', baseUrl: 'http://localhost:11434', cloud: false, contextTokens: 8192, maxOutputTokens: 4096 }],
    ai_model_info: null,
    ai_list_files: [],
    ai_project_state_load: null,
    ai_project_state_save: null,
    unreal_editors: [{ editor: { pid: 1, executable: 'UnrealEditor.exe', project: PROJECT }, project: uproject, mcp, listening: true }],
    unreal_recent_projects: [],
    unreal_remember_project: [PROJECT],
    unreal_readiness: { project: uproject, engine: { version: '5.8.2' }, mcp, checks: [{ id: 'engine', ok: true, detail: '5.8.2' }, { id: 'plugin:ModelContextProtocol', ok: true, detail: '' }, { id: 'autoStart', ok: true, detail: '8000' }, { id: 'toolset', ok: true, detail: '0.1.0' }], toolsetInstalled: '0.1.0', toolsetBundled: '0.1.0', ready: true },
    unreal_connect: [{ name: DBV, description: 'DBV' }, { name: 'editor_toolset.toolsets.scene.SceneTools', description: 'scene' }],
    unreal_list_toolsets: [{ name: DBV, description: 'DBV' }, { name: 'editor_toolset.toolsets.scene.SceneTools', description: 'scene' }],
    generation_status: { spent: 0, budget: 300, hasKey: { tripo: hasKey, worldlabs: false } },
    // Las herramientas de Tripo llegan de Rust (`generation/tools.rs`), las mismas que ve un agente.
    generation_tool_specs: ['generate_3d_model', 'image_to_3d_model', 'rig_model', 'animate_model', 'tripo_run', 'tripo_operations', 'tripo_balance'].map((name) => ({ name, description: name, inputSchema: { type: 'object', properties: {}, required: [] } })),
    generation_jobs: [],
    // El visor 3D carga este GLB de prueba (lo sirve el banco desde tests/fixtures).
    library_file_path: '/__fixtures/models/cubo.glb',
    // REQ-53: la biblioteca por defecto vive en Documentos (la virtualización de la Store escondía la de AppData).
    library_location: { current: 'C:/Users/u/Documents/DBV Unreal AI/Library', default: 'C:/Users/u/Documents/DBV Unreal AI/Library', isDefault: true, migrated: 0 },
    library_list: [entry],
    app_mcp_command: { command: 'C:/Program Files/DBV Unreal AI/dbv-unreal-ai.exe', args: ['--mcp', '--port', '8000'] },
    // Memoria del proyecto (REQ-34, v0.2.0) aún sin activar, con la forma de `MemoryStatus` de Rust. Sin esto la
    // vista Proyecto falla al pintarse y la conexión automática con el editor se queda a medias.
    memory_status: {
      active: false,
      memory: { doc: 'memory', exists: false, text: '', hash: '' },
      tasks: { doc: 'tasks', exists: false, text: '', hash: '' },
      taskList: [],
      summary: '',
      missing: [{ file: 'dbv-unreal-ai/memory.md', text: '# Memoria del proyecto\n' }, { file: 'dbv-unreal-ai/task.md', text: '# Tareas\n' }],
    },
    // La vista Fab busca al abrirse.
    fab_run_tool: { text: '{"listings":[],"next_cursor":null}', fabListings: [] },
    memory_tool_specs: [],
    // REQ-50: comprobación previa de la tarjeta de memoria (sin problemas).
    memory_check_entries: [],
    // REQ-57: herramientas de zonas (se cargan con la IA, como las de memoria).
    zones_tool_specs: [],
    // REQ-58: personajes de Convai (Ajustes y herramienta del asistente).
    convai_characters_spec: { name: 'convai_characters', description: 'x', inputSchema: { type: 'object', properties: {}, required: [] } },
    convai_characters_list: [],
    convai_characters_text: 'No Convai characters are registered yet.',
    // REQ-23, REQ-25: recetas y guías (se cargan con la IA; Ajustes pide el estado de las guías).
    recipes_tool_specs: [{ name: 'recipes_list', description: 'x', inputSchema: { type: 'object', properties: {}, required: [] } }],
    recipes_all: [],
    app_mcp_read_only_tools: ['unreal_list_toolsets', 'recipe_check'],
    guides_tool_spec: { name: 'search_unreal_guides', description: 'x', inputSchema: { type: 'object', properties: { query: { type: 'string' } }, required: ['query'] } },
    guides_status: { folder: null, indexFolder: null, guides: 0, chunks: 0, updated: '', problem: 'No local copy' },
    // REQ-51: contador del pie del turno (sin llamadas del --mcp).
    tool_usage_since: { calls: 0, text: 0, images: 0, clipped: 0 },
  });
}

// El editor y el modelo simulados.
export const customInvoke = `((cmd, args) => {
  if (cmd === 'unreal_call_tool') {
    if (args.tool === 'validate_python') return { text: '', isError: false, value: { ok: true, syntax_error: null, findings: [], checked: 1 } };
    if (args.tool === 'run_python') return { text: '', isError: false, value: { success: true, stdout: '42\\n', stderr: '', warnings: [], error: null, result: 42 } };
    return { text: '{}', isError: false, value: {} };
  }
  if (cmd === 'ai_read_attachment') return { kind: 'image', path: 'C:/refs/barco.png', name: 'barco.png', mime: 'image/png', base64: 'iVBORw==', bytes: 4 };
  if (cmd === 'ai_save_clipboard_image') return { kind: 'image', path: 'C:/refs/portapapeles.png', name: 'portapapeles.png', mime: args.mime || 'image/png', base64: args.data || 'iVBORw==', bytes: 4 };
  if (cmd !== 'ai_chat') return undefined;
  window.__chat.push(args);
  const n = window.__chat.length;
  const call = { type: 'toolCall', id: 't1', name: 'unreal_run_python', arguments: JSON.stringify({ code: 'import unreal\\nresult = 42', purpose: 'Calcular la respuesta' }) };
  const script = n === 1 ? [call, { type: 'done', stopReason: 'tool_use' }] : [{ type: 'text', text: 'Hecho: 42.' }, { type: 'done', stopReason: 'end_turn' }];
  script.forEach((ev, i) => setTimeout(() => window.__emit('ai-stream', { requestId: args.requestId, ...ev }), 15 + i * 8));
  return null;
})`;
