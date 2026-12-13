// =============================================================================
// DBV Unreal AI — Banco de interfaz en el motor de WebView2 (Edge headless)
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// La ventana real con el backend de Rust simulado: conexión automática con el editor, vistas,
// y una conversación en la que el modelo pide Python → la app lo valida → tarjeta de aprobación →
// «Permitir» → se ejecuta y queda en el registro de acciones; y la guía de IAs de F1. @spec REQ-01, REQ-02, REQ-08, REQ-12, REQ-14, REQ-17, REQ-20, REQ-26, REQ-45, REQ-48, RNF-IA.1
//
// Uso: npm run test:e2e   (sin Edge/Chromium se omite). Captura en `$E2E_SCREENSHOT_DIR` si se define.

import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { findEdge, launch } from './harness.mjs';

if (!findEdge()) {
  console.log('Sin Edge/Chromium: se omite este banco (define EDGE_PATH para indicarlo).');
  process.exit(0);
}

const appDir = path.join(path.dirname(path.dirname(path.dirname(fileURLToPath(import.meta.url)))), 'src').replace(/\\/g, '/');
const shots = process.env.E2E_SCREENSHOT_DIR;
const PROJECT = 'D:/Unreal/DBVMCPFirst/DBVMCPFirst.uproject';
const DBV = 'PythonTypes.DBVUnrealAIToolset_0x3D7D6EDD';
const uproject = { path: PROJECT, name: 'DBVMCPFirst', engineAssociation: '5.8', modules: ['DBVMCPFirst'], plugins: [], hasCpp: true };
const mcp = { port: 8000, path: '/mcp', autoStart: true };
const connection = { id: 'c1', name: 'Ollama · qwen3:8b', provider: 'ollama', baseUrl: 'http://localhost:11434', model: 'qwen3:8b', hasKey: false, contextTokens: 8192, supportsTools: true, supportsImages: false };
const entry = { id: 'linterna-1', name: 'Linterna', provider: 'tripo', kind: 'model', prompt: 'lantern', parameters: {}, taskId: 't', createdAt: 1761300000, credits: 30, files: ['model.glb'], thumbnail: null, sentTo: [] };

function extra(connections, hasKey = false) {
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
const customInvoke = `((cmd, args) => {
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

let failed = 0;
const ok = (name, cond, detail = '') => {
  console.log(`${cond ? '  ok ' : '  FALLA'} ${name}${detail ? ' — ' + detail : ''}`);
  if (!cond) failed++;
};
const aiRequests = `performance.getEntriesByType('resource').map((r) => r.name).filter((n) => /\\/ai\\/(aiApp|entry)/.test(n))`;
const shot = async (h, name) => shots && (await h.screenshot(path.join(shots, name)));

// ── Arranque, conexión automática y vistas, sin IA ────────────────────────────────────────────────
{
  const h = await launch({ appDir, docPath: 'C:/x.md', docContent: '', extraInvoke: extra([]), customInvoke });
  try {
    await h.sleep(1200);
    const boot = await h.eval(`return { pill: document.getElementById('unreal-pill').textContent, cls: document.getElementById('unreal-pill').className, ai: ${aiRequests}, ready: document.querySelector('.check-ok')?.textContent ?? '' }`);
    ok('se conecta solo al editor con el servidor MCP activo', boot.pill === 'DBVMCPFirst · UE 5.8 · :8000' && boot.cls.includes('pill--online'), JSON.stringify(boot));
    ok('el diagnóstico dice que el proyecto está preparado', boot.ready.length > 0);
    ok('al arrancar no se carga el asistente de IA (RNF-IA.1)', boot.ai.length === 0, JSON.stringify(boot.ai));
    await shot(h, 'project.png');

    // REQ-138: los tres botones rápidos por defecto son Claro, Oscuro y Sepia; 🎨 abre los once temas.
    const quick = (n) => `document.querySelector('#theme-quick button:nth-child(${n})')`;
    await h.eval(`${quick(3)}.click()`);
    const sepia = await h.eval(`return { theme: document.documentElement.dataset.theme, bg: getComputedStyle(document.body).backgroundColor, pressed: ${quick(3)}.getAttribute('aria-pressed') }`);
    ok('el tema Sepia se aplica con su paleta cálida', sepia.theme === 'sepia' && sepia.bg === 'rgb(250, 243, 224)' && sepia.pressed === 'true', JSON.stringify(sepia));
    await shot(h, 'sepia.png');
    await h.eval(`document.querySelector('#btn-pin').click()`);
    await h.sleep(200);
    ok('la chincheta fija la ventana encima y lo indica', (await h.eval(`return document.querySelector('#btn-pin').getAttribute('aria-pressed')`)) === 'true');
    await h.eval(`document.querySelector('#btn-themes').click()`);
    ok('🎨 abre «Temas y colores» con los once temas', (await h.eval(`return document.querySelectorAll('.dbv-theme [data-theme-id]').length`)) === 11);
    await shot(h, 'themes.png');
    await h.eval(`document.querySelector('[data-theme-id="nord"]').click()`);
    await shot(h, 'themes-nord.png');
    await h.eval(`document.querySelector('.dbv-theme__close').click()`);
    await shot(h, 'nord.png');
    await h.eval(`${quick(2)}.click(); document.querySelector('#btn-pin').click()`);

    await h.eval(`document.querySelector('[data-view="library"]').click()`);
    await h.sleep(500);
    ok('la biblioteca enseña el asset', (await h.eval(`return document.querySelector('.asset-name')?.textContent`)) === 'Linterna');
    await shot(h, 'library.png');
    await h.eval(`[...document.querySelectorAll('.asset-card button')].find((b) => b.textContent === 'Ver en 3D').click()`);
    await h.sleep(2500);
    const viewer = await h.eval(`return { canvas: Boolean(document.querySelector('#app-modal-card .viewer-stage canvas')), error: document.querySelector('#app-modal-card .check-fail')?.textContent ?? '', open: !document.getElementById('app-modal').classList.contains('hidden'), text: document.getElementById('app-modal-card').textContent }`);
    ok('«Ver en 3D» pinta el modelo con WebGL (REQ-31)', viewer.open && viewer.canvas && !viewer.error && !viewer.text.includes('null'), JSON.stringify(viewer));
    await shot(h, 'viewer.png');
    await h.eval(`document.getElementById('app-modal').click()`);
    ok('al cerrar el visor se libera el lienzo', (await h.eval(`return document.querySelectorAll('.viewer-stage canvas').length`)) === 0);

    await h.eval(`document.querySelector('[data-view="generate"]').click()`);
    await h.sleep(400);
    const gen = await h.eval(`return { disabled: document.querySelector('#view-generate .btn-primary').disabled, text: document.getElementById('view-generate').textContent }`);
    ok('sin clave de Tripo no se puede generar y se explica', gen.disabled && /clave de Tripo|Tripo key/.test(gen.text));
    await shot(h, 'generate.png');

    await h.eval(`document.querySelector('[data-view="settings"]').click()`);
    await h.sleep(400);
    ok('Ajustes da la configuración MCP para otros agentes', (await h.eval(`return document.querySelector('#view-settings pre')?.textContent ?? ''`)).includes('--mcp'));
    await shot(h, 'settings.png');

    // F1 → «Guía de IAs»: la guía común de todas las apps DBV (REQ-48), con las pestañas visibles y sin desbordar.
    await h.eval(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'F1', bubbles: true }))`);
    await h.sleep(600);
    await h.eval(`document.querySelector('[data-help-tab="ai"]').click()`);
    await h.sleep(1500);
    const guide = await h.eval(`const body = document.getElementById('help-content'); const tab = document.querySelector('[data-help-tab="ai"]'); return { title: body.querySelector('h2')?.textContent ?? '', copy: body.querySelectorAll('.ai-guide__copy').length, tabHeight: tab.getBoundingClientRect().height, overflowX: body.scrollWidth - body.clientWidth }`);
    ok('F1 → «Guía de IAs» muestra la guía común de la app (REQ-48)', guide.title.includes('DBV Unreal AI') && guide.copy > 3, JSON.stringify(guide));
    ok('las pestañas de la ayuda se ven y la guía no desborda a lo ancho', guide.tabHeight >= 20 && guide.overflowX <= 1, JSON.stringify(guide));
    await shot(h, 'help-ai-guide.png');
    await h.eval(`document.getElementById('help-close').click()`);

    // «Acerca de» (REQ-45): logo, versión, enlaces oficiales y plataforma; se cierra con ✕.
    await h.eval(`document.getElementById('btn-about').click()`);
    await h.sleep(400);
    const about = await h.eval(`const m = document.getElementById('about-modal'); return { open: !m.classList.contains('hidden'), logo: Boolean(m.querySelector('img')), version: document.getElementById('about-version').textContent, web: document.getElementById('about-link-web')?.href ?? '', github: document.getElementById('about-link-github')?.href ?? '', platform: document.getElementById('about-platform-val').textContent }`);
    ok('«Acerca de» enseña logo, versión, enlaces y plataforma (REQ-45)', about.open && about.logo && about.version.includes('9.9.9-e2e') && about.web.includes('davidbuenov.com') && about.github.includes('github.com/davidbuenov/dbv-unreal-ai') && ['windows', 'macos', 'linux'].includes(about.platform), JSON.stringify(about));
    await shot(h, 'about.png');
    await h.eval(`document.getElementById('about-close').click()`);
    ok('«Acerca de» se cierra con ✕', await h.eval(`return document.getElementById('about-modal').classList.contains('hidden')`));
    const errs = h.errors();
    ok('sin excepciones ni console.error', errs.length === 0, JSON.stringify(errs.slice(0, 3)));
  } finally {
    await h.close();
  }
}

// ── Conversación: Python validado, aprobación y registro ──────────────────────────────────────────
{
  const h = await launch({ appDir, docPath: 'C:/x.md', docContent: '', extraInvoke: extra([connection], true), customInvoke, width: 1400, height: 900, port: 9334 });
  try {
    await h.sleep(1200);
    await h.eval(`document.querySelector('[data-view="chat"]').click()`);
    await h.sleep(1500);
    ok('la Conversación abre el asistente (hay una IA conectada)', await h.eval(`return !!document.querySelector('.ai-panel__input') && document.getElementById('ai-connect-modal').classList.contains('hidden')`));
    const start = await h.eval(`return { suggestions: [...document.querySelectorAll('.ai-panel__suggestion:not(.ai-panel__suggestion--recipes)')].map((b) => b.textContent), recipesSuggestion: document.querySelector('.ai-panel__suggestion--recipes')?.textContent ?? null, contextHidden: document.querySelector('.ai-panel__context')?.classList.contains('hidden') ?? null, placeholder: document.querySelector('.ai-panel__input')?.placeholder }`);
    ok('las sugerencias de la conversación son de Unreal, no de un editor de texto', start.suggestions.length === 3 && start.suggestions.join(' ').includes('nivel') && !/documento|ortograf|tabla/i.test(start.suggestions.join(' ')), JSON.stringify(start.suggestions));
    ok('el campo de texto habla del proyecto de Unreal', /Unreal/.test(start.placeholder ?? ''), start.placeholder);
    ok('la conversación vacía ofrece las recetas junto a las sugerencias', start.recipesSuggestion === '📋 Ver las recetas guiadas', start.recipesSuggestion);
    // REQ-23: el botón de recetas se ve (el usuario no lo encontraba).
    const recipesButton = await h.eval(`const b = document.querySelector('.ai-panel__recipes'); if (!b) return null; const r = b.getBoundingClientRect(); return { hidden: b.classList.contains('hidden'), w: Math.round(r.width), h: Math.round(r.height), text: b.textContent }`);
    ok('el botón «📋 Recetas» se ve en la conversación', recipesButton && !recipesButton.hidden && recipesButton.w > 0 && recipesButton.h > 0, JSON.stringify(recipesButton));
    await shot(h, 'conversation-composer.png');
    ok('cargar la IA no borra el estado de la conexión de la píldora', (await h.eval(`return document.getElementById('unreal-pill').textContent`)) === 'DBVMCPFirst · UE 5.8 · :8000');
    await h.eval(`const i = document.querySelector('.ai-panel__input'); i.value = '¿Cuánto es la respuesta?'; i.dispatchEvent(new Event('input', { bubbles: true }));`);
    await h.key('Enter', 'Enter', 13);
    await h.sleep(1200);
    const card = await h.eval(`const c = document.querySelector('.unreal-approval'); return c ? { code: c.querySelector('pre').textContent, purpose: c.querySelector('.unreal-approval__purpose')?.textContent } : null`);
    ok('aparece la tarjeta de aprobación con el código entero', card?.code === 'import unreal\nresult = 42' && card.purpose === 'Calcular la respuesta', JSON.stringify(card));
    const before = await h.eval(`return window.__calls.filter((c) => c[0] === 'unreal_call_tool').map((c) => c[1].tool)`);
    // Antes de aprobar: el Python se ha validado y no se ha ejecutado. Las demás llamadas son de solo lectura
    // (v0.2.0: identidad del editor para las varias instancias, REQ-07, y contador de deshacer, REQ-40).
    const readOnly = ['get_project_info', 'get_undo_count', 'validate_python'];
    ok('antes de aprobar solo se ha VALIDADO, no ejecutado', before.includes('validate_python') && !before.includes('run_python') && before.every((tool) => readOnly.includes(tool)), JSON.stringify(before));
    const tools = await h.eval(`return (window.__chat[0].request.tools || []).map((t) => t.name)`);
    ok('el modelo recibe las herramientas de Unreal y de generación', ['unreal_list_toolsets', 'unreal_run_python', 'generate_3d_model', 'rig_model', 'animate_model', 'tripo_run', 'library_send_to_unreal'].every((n) => tools.includes(n)), JSON.stringify(tools));
    const system = await h.eval(`return window.__chat[0].request.messages[0].content`);
    ok('el prompt de sistema es el de Unreal, con el proyecto', system.includes('Unreal Engine assistant') && system.includes('DBVMCPFirst') && system.includes('/Game/DBV'));
    await shot(h, 'approval.png');

    await h.eval(`document.querySelector('.unreal-approval .btn-primary').click()`);
    await h.sleep(1200);
    const after = await h.eval(`return { tools: window.__calls.filter((c) => c[0] === 'unreal_call_tool').map((c) => c[1].tool), run: window.__calls.find((c) => c[0] === 'unreal_call_tool' && c[1].tool === 'run_python')?.[1], text: [...document.querySelectorAll('.ai-msg--assistant')].map((n) => n.textContent).join(' '), log: document.querySelectorAll('#action-log .action-entry').length }`);
    ok('«Permitir» ejecuta el código con su tiempo largo', after.run?.arguments?.code === 'import unreal\nresult = 42' && after.run.timeoutSecs === 180, JSON.stringify(after.run));
    ok('la IA termina la respuesta', after.text.includes('Hecho: 42.'), after.text);
    ok('el registro guarda la validación y la ejecución', after.log === 2, String(after.log));
    await shot(h, 'chat.png');

    // Adjuntar una imagen de referencia (REQ-32): un modelo local sin visión recibe su nombre y su ruta, y se avisa.
    await h.eval(`window.__TAURI__.dialog = { open: async () => ['C:/refs/barco.png'] }; document.querySelector('.ai-panel__attach-files').click()`);
    await h.sleep(400);
    ok('📎 adjunta la imagen y la enseña como etiqueta', (await h.eval(`return document.querySelector('.ai-panel__attachments').textContent`)).includes('🖼 barco.png'));
    await h.eval(`const i = document.querySelector('.ai-panel__input'); i.focus(); i.value = 'Haz un barco como este'; i.dispatchEvent(new Event('input', { bubbles: true }));`);
    await h.key('Enter', 'Enter', 13);
    await h.sleep(1200);
    const attached = await h.eval(`const m = window.__chat.at(-1).request.messages.filter((x) => x.role === 'user').at(-1); return { text: m.content, images: (m.images || []).length, note: [...document.querySelectorAll('.ai-note')].map((n) => n.textContent).join(' '), chips: document.querySelector('.ai-panel__attachments').textContent }`);
    ok('el modelo recibe la ruta de la imagen para usarla con Tripo', attached.text.includes('local file: C:/refs/barco.png') && attached.images === 0, JSON.stringify(attached));
    ok('se avisa de que este modelo no ve imágenes', /no ve imágenes/.test(attached.note), attached.note);
    ok('el adjunto vale para un turno', !attached.chips.includes('barco.png'), attached.chips);
    const errs = h.errors();
    ok('sin excepciones ni console.error', errs.length === 0, JSON.stringify(errs.slice(0, 3)));
  } finally {
    await h.close();
  }
}

console.log(failed ? `\n${failed} fallos` : '\nTodo correcto');
process.exit(failed ? 1 : 0);
