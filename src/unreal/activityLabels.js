// =============================================================================
// DBV Unreal AI — Nombre para personas de lo que hace cada herramienta
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-150
//
// Las familias salen de las llamadas reales de los agentes en UE y UEFN. Una herramienta sin familia se enseña con su
// nombre en palabras («SetSplinePoint» → «Set spline point»): nunca se oculta.

import { t } from '../ai/i18nBridge.js';
import { ownTool } from './agentPermissions.js';
import { classifyTool } from './permissions.js';

const normal = (name) => String(name ?? '').split('.').pop().replace(/[_\s-]/g, '').toLowerCase();

/** Familia → [tipo, herramientas]. `modify` cuenta como cambio en el resumen del turno; `other` (guardar, compilar…) no. */
const FAMILIES = {
  verseApi: ['read', 'verse_api_search'],
  verseReference: ['read', 'verse_reference uefn_recipes_list uefn_recipe_check recipes_list recipe_check search_unreal_guides'],
  tools: ['read', 'unreal_list_toolsets unreal_describe_toolset unreal_describe_python_api'],
  look: ['read', 'FindActors DescribeWorld GetActorTransform GetActorBounds GetComponents TraceWorld unreal_scene_summary editor_state ListActors GetActors GetSelectedActors GetFolders SetCameraTransform GetCameraTransform'],
  capture: ['read', 'unreal_capture_viewport RecordViewport CaptureViewport'],
  deviceRead: ['read', 'ListDeviceAssets ListClassicDeviceOptions GetClassicDeviceOptionValues GetClassicDeviceOptions'],
  assetsRead: ['read', 'FindAssets Search ListAssets ValidateAssets library_list unreal_list_metahumans'],
  propertiesRead: ['read', 'GetProperties ListProperties'],
  codeRead: ['read', 'ReadFile ListFiles GetWorkspaceFolders search_files get_outline'],
  blueprintRead: ['read', 'read_graph_dsl list_graphs find_nodes'],
  logs: ['read', 'GetLogEntries uefn_verse_output uefn_client_log GetVerseOutput'],
  memoryRead: ['read', 'project_memory_read project_tasks_list'],
  place: ['modify', 'AddToSceneFromAsset AddToSceneFromClass PlaceDevice SpawnActor'],
  remove: ['modify', 'RemoveFromScene DeleteActor DeleteActors DestroyActor DeleteAsset DeleteAssets DeleteEntity'],
  move: ['modify', 'SetActorTransform SetActorLocation SetActorRotation'],
  organize: ['modify', 'SetActorFolder SetLabel SetActorLabel RenameAsset MoveAsset'],
  device: ['modify', 'SetClassicDeviceOption SetClassicDeviceOptions'],
  properties: ['modify', 'SetProperties SetProperty'],
  material: ['modify', 'AddExpression ConnectExpressions ConnectToOutput SetVectorParameter SetScalarParameter SetTextureParameter Recompile'],
  code: ['modify', 'WriteFile Replace propose_changes'],
  import: ['modify', 'ImportFile library_send_to_unreal library_import uefn_import_model'],
  python: ['modify', 'unreal_run_python run_python execute_python'],
  generate: ['modify', 'generate_3d_model generate_world'],
  memory: ['modify', 'project_memory_propose project_task_update project_tasks_propose'],
  save: ['other', 'SaveActor SaveAsset SaveAssets SaveLevel SaveAll'],
  compile: ['other', 'BuildAll compile_project compile_project_code'],
  jobs: ['read', 'generation_jobs'],
  session: ['other', 'uefn_session_start uefn_session_push uefn_game uefn_session_stop uefn_session_status'],
  versions: ['other', 'CheckIn GetRevisionControlStatus'],
  publish: ['read', 'uefn_publish_check uefn_publish_memory uefn_publish_profile uefn_publish_images'],
  publishImages: ['modify', 'uefn_publish_fit_image uefn_publish_capture'],
  profiler: ['other', 'uefn_publish_profile_start uefn_publish_profile_stop'],
};

const FAMILY_OF = new Map(Object.entries(FAMILIES).flatMap(([family, [, tools]]) => tools.split(' ').map((tool) => [normal(tool), family])));

/** Tipos de herramienta del protocolo ACP: lo que el agente hace con sus propias herramientas. */
const ACP_KINDS = { read: ['agentRead', 'read'], search: ['agentSearch', 'read'], fetch: ['agentFetch', 'read'], edit: ['agentEdit', 'modify'], delete: ['agentDelete', 'modify'], move: ['agentMove', 'modify'], execute: ['agentRun', 'modify'] };

/** `SetSplinePoint` → `Set spline point`. */
function words(name) {
  const text = String(name ?? '').split('.').pop().replace(/([a-z0-9])([A-Z])/g, '$1 $2').replace(/[_-]+/g, ' ').trim().toLowerCase();
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** Argumentos que nombran lo que se toca (los mismos que `tool_activity.rs`, para el asistente integrado). */
const NAMES = ['label', 'devicepath', 'actor', 'entity', 'instance', 'assetname', 'assetpath', 'path', 'filepath', 'blueprint', 'graph', 'name', 'query', 'topic', 'namefilter', 'title', 'toolsetname', 'toolset', 'folderpath', 'file'];

function targetOf(args) {
  const entries = Object.entries(args ?? {}).map(([key, value]) => [normal(key), typeof value === 'string' ? value : value?.refPath]);
  const found = NAMES.map((name) => entries.find(([key, value]) => key === name && value)?.[1]).find(Boolean) ?? '';
  const last = found.startsWith('/') ? found.split(/[/:]/).filter(Boolean).at(-1).replace(/^(.+)\.\1$/, '$1').replace(/^PersistentLevel\./, '') : found;
  return last.split('_UAID_')[0].replace(/_C$/, '').slice(0, 80);
}

/**
 * Cómo enseñar una llamada.
 * @param {{tool?: string, action?: string, args?: object, target?: string, acpKind?: string, title?: string}} call `action`
 *   es la herramienta del editor en `unreal_call_tool`; `acpKind` y `title`, los de una herramienta propia del agente.
 * @param {string[]} [readOnlyTools] Las de la app que solo leen.
 * @returns {{key: string, label: string, kind: 'read'|'modify'|'other', target: string}}
 * @spec REQ-150
 */
export function describeActivity({ tool = '', action = '', args = null, target = '', acpKind = '', title = '' }, readOnlyTools = []) {
  const viaEditor = tool === 'unreal_call_tool';
  const name = (viaEditor ? action || String(args?.tool ?? '') : tool) || tool;
  if (!name) {
    const [key, kind] = ACP_KINDS[acpKind] ?? [null, 'other'];
    return key ? { key, label: t(`act.${key}`), kind, target: title } : { key: `agent:${title}`, label: title, kind, target: '' };
  }
  const shown = target || targetOf(viaEditor ? args?.arguments : args);
  const family = FAMILY_OF.get(normal(name));
  if (family) return { key: family, label: t(`act.${family}`), kind: FAMILIES[family][0], target: shown };
  const read = readOnlyTools.includes(name) || classifyTool(name) === 'read';
  return { key: `tool:${normal(name)}`, label: words(name), kind: read ? 'read' : 'modify', target: shown };
}

/** Una llamada como la cuenta un agente (`title`, `kind`, `args`) o el asistente integrado (`tool`, `args`), para `describeActivity`. */
export function ownCall({ tool = '', title = '', kind = '', args = null }) {
  return { tool: tool || ownTool({ toolCall: { title } }) || '', args, acpKind: kind, title };
}

/** Cada cuánto se mira qué ha hecho el agente (ms). */
const POLL_MS = 1000;

/**
 * Sigue lo que el `--mcp` de un agente anota mientras dura el turno.
 * @param {{read: (since: number) => Promise<{ok: boolean, value?: Array}>, since: number, onEntry: (entry: object) => void}} deps
 * @returns {{stop: () => Promise<void>}} `stop` lee lo último antes de parar.
 * @spec REQ-150
 */
export function followActivity({ read, since, onEntry }) {
  const seen = new Set();
  let from = since;
  let reading = null;
  const poll = () => {
    reading ??= (async () => {
      const result = await read(from).catch(() => null);
      for (const entry of result?.ok ? result.value : []) {
        const id = `${entry.id}:${entry.done}`;
        // Se vuelve a leer desde el último milisegundo visto: puede haber más llamadas en él.
        if (seen.has(id)) continue;
        seen.add(id);
        from = Math.max(from, entry.at);
        onEntry(entry);
      }
    })().finally(() => (reading = null));
    return reading;
  };
  const timer = setInterval(poll, POLL_MS);
  return {
    async stop() {
      clearInterval(timer);
      await reading;
      await poll();
    },
  };
}
