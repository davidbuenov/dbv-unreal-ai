// =============================================================================
// DBV Unreal AI — Puente IPC de Unreal, generación y biblioteca
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// Mismo contrato que `src/ai/backend.js`: todo devuelve `{ok, value}` o `{ok: false, error}`,
// nunca una excepción. Ningún comando devuelve una clave de API (solo `hasKey`).

import { call, on } from '../ai/backend.js';

export { on };

// ─── Unreal ──────────────────────────────────────────────────────────
export const unrealEngines = () => call('unreal_engines');
export const uefnOverview = () => call('uefn_overview');
export const uefnOpen = () => call('uefn_open');
export const uefnPickInstall = (folder) => call('uefn_pick_install', { folder });
export const uefnClearInstall = () => call('uefn_clear_install');
export const uefnAddProject = (path) => call('uefn_add_project', { path });
export const uefnDiagnostics = (path) => call('uefn_diagnostics', { path });
export const uefnEnablePython = (endpoint) => call('uefn_enable_python', { endpoint });
export const uefnToolPolicy = () => call('uefn_tool_policy');
export const uefnSkillStatus = (path) => call('uefn_skill_status', { path });
export const uefnSkillInstall = (path, scope) => call('uefn_skill_install', { path, scope });
export const uefnSkillUpdate = (path) => call('uefn_skill_update', { path });
export const uefnVerseSpecs = () => call('uefn_verse_specs');
/** Herramientas de animación (Kimodo, REQ-133..REQ-137). */
export const animationToolSpecs = () => call('animation_tool_specs');
export const animationToolRun = (endpoint, name, args) => call('animation_tool_run', { endpoint, name, args });
export const uefnVerseRun = (name, args, project) => call('uefn_verse_run', { name, args, project });
export const uefnBuildVerse = (endpoint, project) => call('uefn_build_verse', { endpoint, project });
export const uefnSessionSpecs = () => call('uefn_session_specs');
export const uefnSessionRun = (endpoint, name, args) => call('uefn_session_run', { endpoint, name, args });
export const uefnRecipesAll = () => call('uefn_recipes_all');
export const uefnRecipePrompt = (id) => call('uefn_recipe_prompt', { id });
export const uefnRecipesSpecs = () => call('uefn_recipes_specs');
export const uefnRecipesRun = (endpoint, project, name, args) => call('uefn_recipes_run', { endpoint, project, name, args });
// Publicar una isla (REQ-152): revisión de solo lectura para la IA y para la vista.
export const uefnPublishSpecs = () => call('uefn_publish_specs');
export const uefnPublishRun = (endpoint, project, name, args = null) => call('uefn_publish_run', { endpoint, project, name, args });
export const uefnPublishReview = (endpoint, project) => call('uefn_publish_review', { endpoint, project });
export const uefnPublishSize = (endpoint, project, refresh) => call('uefn_publish_size', { endpoint, project, refresh });
export const uefnPublishGuideLoad = (project) => call('uefn_publish_guide_load', { project });
export const uefnPublishReadMd = (project, name) => call('uefn_publish_read_md', { project, name });
export const uefnPublishImagesCheck = (project) => call('uefn_publish_images_check', { project });
export const uefnPublishMemoryReport = (endpoint) => call('uefn_publish_memory_report', { endpoint });
export const uefnShowObjectAvailable = (endpoint) => call('uefn_show_object_available', { endpoint });
export const uefnShowObject = (endpoint, path) => call('uefn_show_object', { endpoint, path });
export const uefnPublishProfileReport = (endpoint) => call('uefn_publish_profile_report', { endpoint });
export const uefnPublishProfilePending = (project) => call('uefn_publish_profile_pending', { project });
export const uefnPublishGuideSave = (project, guide) => call('uefn_publish_guide_save', { project, guide });
export const uefnPublishFingerprint = (project) => call('uefn_publish_fingerprint', { project });
export const uefnKitInfo = () => call('uefn_kit_info');
export const uefnKitRun = (command, confirmed = false) => call('uefn_kit_run', { command, confirmed });
export const unrealEditors = () => call('unreal_editors');
export const unrealReadProject = (path) => call('unreal_read_project', { path });
export const unrealRecentProjects = () => call('unreal_recent_projects');
export const unrealRememberProject = (path) => call('unreal_remember_project', { path });
export const unrealOpenProject = (path) => call('unreal_open_project', { path });
export const unrealConnect = (endpoint) => call('unreal_connect', { endpoint });
export const unrealGetProjectSettings = () => call('unreal_get_project_settings');
export const unrealSetProjectSettings = (settings) => call('unreal_set_project_settings', { settings });
export const unrealListToolsets = (endpoint) => call('unreal_list_toolsets', { endpoint });
export const unrealDescribeToolset = (endpoint, toolset) => call('unreal_describe_toolset', { endpoint, toolset });
/** Por qué la IA no puede cambiar ese fichero del proyecto, o `null` (REQ-22). */
export const unrealCodePathProblem = (relative, uefn = false) => call('unreal_code_path_problem', { relative, uefn });
/** Cómo compilar esos ficheros cambiados: `{mode: 'nothing'|'liveCoding'|'editorClosed', files?}` (REQ-22). */
export const unrealCompilePlan = (paths) => call('unreal_compile_plan', { paths });
/** Compila con Live Coding en el editor conectado (REQ-22). */
export const unrealCompileLive = (endpoint) => call('unreal_compile_live', { endpoint });
/** Compila el editor del proyecto con UBT; el editor tiene que estar cerrado (REQ-22). */
export const unrealBuildProject = (path) => call('unreal_build_project', { path });
/** Recetas guiadas (REQ-23): la lista, el prompt de una, las definiciones de sus herramientas y su ejecución. */
export const recipesAll = () => call('recipes_all');
export const recipesPrompt = (id) => call('recipes_prompt', { id });
export const recipesToolSpecs = () => call('recipes_tool_specs');
export const recipesRunTool = (endpoint, name, args) => call('recipes_run_tool', { endpoint, name, args });
/** Caja negra (REQ-92): las definiciones de `session_*` y su ejecución desde el asistente (D69). */
export const sessionsToolSpecs = () => call('sessions_tool_specs');
/** ¿Hay una grabación en marcha en el proyecto? Solo lee ficheros (REQ-94). */
export const sessionsActive = (project) => call('sessions_active', { project: project ?? null });
export const sessionsRunTool = (project, endpoint, name, args) => call('sessions_run_tool', { project: project ?? null, endpoint: endpoint ?? null, name, args });
/** Motor elegido a mano para un proyecto (REQ-119). */
export const unrealPickEngine = (project, folder) => call('unreal_pick_engine', { project, folder });
export const unrealClearEngine = (project) => call('unreal_clear_engine', { project });
/** Fab (REQ-105): las definiciones de `fab_*` y su ejecución (la búsqueda funciona sin editor). */
export const fabToolSpecs = () => call('fab_tool_specs');
export const fabRunTool = (endpoint, engineVersion, name, args, project = null) => call('fab_run_tool', { endpoint: endpoint ?? null, engineVersion: engineVersion ?? null, project: project ?? null, name, args });
/** Guías de Unreal sin red (REQ-25): estado de la copia local, elegir su carpeta, buscar y la definición de la herramienta. */
export const guidesStatus = () => call('guides_status');
export const guidesSetFolder = (folder) => call('guides_set_folder', { folder });
export const guidesSearch = (query, limit) => call('guides_search', { query, limit: limit ?? null });
export const guidesToolSpec = () => call('guides_tool_spec');
/** Herramientas de solo lectura del servidor MCP de la app: sus permisos se conceden solos (REQ-12). */
export const appMcpReadOnlyTools = () => call('app_mcp_read_only_tools');
export const unrealCallTool = (endpoint, toolset, tool, args, timeoutSecs) => call('unreal_call_tool', { endpoint, toolset, tool, arguments: args ?? {}, timeoutSecs: timeoutSecs ?? null });
export const unrealReadiness = (path) => call('unreal_readiness', { path });
export const unrealPreparePlan = (path, variant, port, kimodo = false) => call('unreal_prepare_plan', { path, variant, port: port ?? null, kimodo });
export const unrealPrepareApply = (path, variant, port, kimodo = false) => call('unreal_prepare_apply', { path, variant, port: port ?? null, kimodo });
/** Estado de Kimodo; con `endpoint`, completado con la sonda del editor (REQ-132). */
export const unrealKimodoStatus = (path, endpoint) => call('unreal_kimodo_status', { path, endpoint: endpoint ?? null });
export const unrealPrepareRevert = (path, backup) => call('unreal_prepare_revert', { path, backup });
export const unrealCaptureViewport = (endpoint, annotate, detail = 'normal') => call('unreal_capture_viewport', { endpoint, annotate: Boolean(annotate), detail });
export const unrealGetUndoCount = async (endpoint) => {
  let count = null;
  const res = await unrealCallTool(endpoint, '', 'get_undo_count', {});
  if (res.ok && res.value) {
    const data = typeof res.value === 'string' ? JSON.parse(res.value) : res.value;
    count = data.active_undo_count ?? null;
  }
  return count;
};
export const unrealUndoTurn = async (endpoint, count, expectedCurrent) => {
  let result = { success: false, error: 'unknown error' };
  const res = await unrealCallTool(endpoint, '', 'undo_turn', { count, expected_current: expectedCurrent ?? 0 });
  if (res.ok && res.value) {
    result = typeof res.value === 'string' ? JSON.parse(res.value) : res.value;
  } else if (!res.ok) {
    result = { success: false, error: res.error ?? 'unreal call failed' };
  }
  return result;
};
export const appMcpCommand = (port, project = null) => call('app_mcp_command', { port, project });
/** Imagen (base64) o documento que el usuario eligió para adjuntar a la conversación (REQ-32). */
export const aiReadAttachment = (path) => call('ai_read_attachment', { path });
/** Guarda en disco una imagen pegada del portapapeles (`Ctrl+V`) y devuelve `{kind: 'image', path, name, mime, base64}` (REQ-68). */
export const aiSaveClipboardImage = (mime, data, name = null) => call('ai_save_clipboard_image', { mime, data, name });
/** Diagnóstico sin secretos para una incidencia (RNF-08). */
export const appDiagnostics = (project = null) => call('app_diagnostics', { project });

// ─── Generación y biblioteca ─────────────────────────────────────────
export const generationStatus = () => call('generation_status');
export const generationSetKey = (service, key) => call('generation_set_key', { service, key });
export const generationDeleteKey = (service) => call('generation_delete_key', { service });
export const generationSetBudget = (credits, service) => call('generation_set_budget', { credits, service: service ?? null });
/** `dbv` (por defecto) o `epic` (plugin GaussianSplat de UE 5.9). @spec REQ-114 */
export const generationSetSplatRenderer = (renderer) => call('generation_set_splat_renderer', { renderer });
/** Herramientas de Tripo para el asistente integrado: las mismas que ve un agente por MCP (D10). */
export const generationToolSpecs = () => call('generation_tool_specs');
/** Qué hará una herramienta y cuánto cuesta, sin gastar (tarjeta de coste). */
export const generationPrepare = (tool, args) => call('generation_prepare', { tool, args });
export const generationLaunch = (tool, args) => call('generation_launch', { tool, args, confirmCost: true });
export const generationCheckLocalAudio = (url = null) => call('generation_check_local_audio', { url });
export const generationGenerateSound = ({ provider, prompt, name = null, duration = 5, loop = false, localUrl = null, negativePrompt = null, steps = null, cfgScale = null, seed = null }) => call('generation_generate_sound', { provider, prompt, name, duration, loop, localUrl, negativePrompt, steps, cfgScale, seed });
export const generationSearchFreesound = (query, pageSize = 15) => call('generation_search_freesound', { query, pageSize });
export const generationSaveSoundUrl = ({ url, name, prompt = null, duration = null }) => call('generation_save_sound_url', { url, name, prompt, duration });
export const generationOperations = (operation) => call('generation_operations', { operation: operation || null });
export const generationBalance = () => call('generation_balance');
export const generationWorldLabsBalance = () => call('generation_worldlabs_balance');
export const generationElevenlabsBalance = () => call('generation_elevenlabs_balance');
export const generationSuggestName = (prompt) => call('generation_suggest_name', { prompt });
export const generationPresets = () => call('generation_presets');
/** Trabajos de la sesión (también los de un agente), con su consola. */
export const generationJobs = () => call('generation_jobs');
export const generationCancel = (jobId) => call('generation_cancel', { jobId });
export const libraryList = () => call('library_list');
export const libraryRemove = (id) => call('library_remove', { id });
export const libraryFilePath = (id, file) => call('library_file_path', { id, file });
export const libraryRecordSent = (id, project, assetPath) => call('library_record_sent', { id, project, assetPath });
/** Código fijo que coloca un mundo con su escala métrica y el suelo en Z = 0, o null sin metadatos (REQ-18). */
export const libraryWorldPlaceCode = (id, splatLabel, colliderAsset, name) => call('library_world_place_code', { id, splatLabel, colliderAsset, name });
/** Código fijo para cargar un splat con el plugin de Epic (REQ-114). */
export const libraryEpicSplatCode = (sourceFile, actorLabel) => call('library_epic_splat_code', { sourceFile, actorLabel });
export const libraryLocation = () => call('library_location');
export const librarySetLocation = (path, copyExisting) => call('library_set_location', { path: path || null, copyExisting: Boolean(copyExisting) });
export const libraryImport = (paths) => call('library_import', { paths });
export const libraryImportUrl = (url, name) => call('library_import_url', { url, name: name || null });
export const libraryRename = (id, name) => call('library_rename', { id, name });
export const libraryEntryDir = (id) => call('library_entry_dir', { id });
export const librarySaveThumbnail = (id, png) => call('library_save_thumbnail', { id, png });
export const librarySaveOutfitFromUnreal = (stagingDir, name) => call('library_save_outfit_from_unreal', { stagingDir, name: name || null });
export const generationAllowReference = (path) => call('generation_allow_reference', { path });
/** Control de versiones del proyecto y punto de guardado en Git. @spec REQ-147 */
export const projectVersioning = (project) => call('project_versioning', { project });
/** Repara la caché de Lore con UEFN cerrado, sin tocar los ficheros del proyecto. @spec REQ-148 */
export const loreRepair = (project) => call('lore_repair', { project });
export const projectCheckpoint = (project, expected) => call('project_checkpoint', { project, expected });
// Memoria y tareas del proyecto (`dbv-unreal-ai/` junto al `.uproject`, REQ-34..REQ-38).
export const memoryStatus = (project) => call('memory_status', { project });
export const memoryActivate = (project) => call('memory_activate', { project });
export const memoryApply = (project, doc, baseHash, edit) => call('memory_apply', { project, doc, baseHash, edit });
export const convaiCharactersList = () => call('convai_characters_list');
export const convaiCharactersSave = (characters) => call('convai_characters_save', { characters });
export const convaiCharactersText = () => call('convai_characters_text');
export const convaiCharactersSpec = () => call('convai_characters_spec');
export const zonesToolSpecs = () => call('zones_tool_specs');
export const zonesPreview = (args) => call('zones_preview', { args });
export const zonesApply = (endpoint, zones) => call('zones_apply', { endpoint, zones });
export const zonesList = (endpoint) => call('zones_list', { endpoint });
/** Principio y final de cada llamada del `--mcp` de un agente, desde `since` (ms). @spec REQ-150 */
export const toolActivitySince = (project, since) => call('tool_activity_since', { project, since: Math.floor(Number(since) || 0) });
export const toolUsageSince = (project, since) => call('tool_usage_since', { project, since: Math.floor(Number(since) || 0) });
export const memoryCheckEntries = (project, entries) => call('memory_check_entries', { project, entries });
export const memoryToolSpecs = () => call('memory_tool_specs');
export const memoryPlanPreview = (args) => call('memory_plan_preview', { args });
export const memoryTaskUpdate = (project, endpoint, title, done, byAi) => call('memory_task_update', { project, endpoint: endpoint ?? null, title, done, byAi });

// ─── Progreso de los trabajos ────────────────────────────────────────
// El oyente se registra ANTES de lanzar un trabajo y guarda lo que llega: un fallo inmediato (una clave
// mala) emite «failed» en milisegundos, y si nadie escuchaba aún la interfaz se quedaba «En cola…»
// hasta el tiempo límite (hallazgo Crítico de `/code-simplify`).
const FINAL_STAGES = ['done', 'failed', 'cancelled'];
const jobHistory = new Map();
const jobWaiters = new Map();
let jobListener = null;

/** Escucha `generation-progress` una sola vez para toda la app. */
export function listenJobs() {
  jobListener ??= on('generation-progress', (progress) => {
    const history = jobHistory.get(progress.jobId) ?? [];
    history.push(progress);
    jobHistory.set(progress.jobId, history);
    for (const waiter of jobWaiters.get(progress.jobId) ?? []) waiter(progress);
  });
  return jobListener;
}

/** Lanza una herramienta de generación ya confirmada con el oyente registrado. Devuelve los ids de sus trabajos. */
export async function launch(tool, args) {
  await listenJobs();
  return generationLaunch(tool, args);
}

/** Espera el final de un trabajo (`done`, `failed` o `cancelled`), con lo que ya hubiera llegado incluido. */
export function waitJob(jobId, timeoutMs, onProgress = () => {}) {
  return new Promise((resolve) => {
    const waiters = jobWaiters.get(jobId) ?? [];
    let settled = false;
    const timer = setTimeout(() => finish({ jobId, stage: 'failed', error: 'timeout' }), timeoutMs);
    function finish(result) {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      jobWaiters.set(jobId, (jobWaiters.get(jobId) ?? []).filter((w) => w !== receive));
      resolve(result);
    }
    function receive(progress) {
      onProgress(progress);
      if (FINAL_STAGES.includes(progress.stage)) finish(progress);
    }
    jobWaiters.set(jobId, [...waiters, receive]);
    listenJobs();
    for (const past of jobHistory.get(jobId) ?? []) receive(past);
  });
}
