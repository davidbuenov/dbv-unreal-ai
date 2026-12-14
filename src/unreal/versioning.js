// =============================================================================
// DBV Unreal AI — Control de versiones del proyecto: estado, punto de guardado y recordatorio
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-147
//
// Dos caminos para guardar una versión, siempre con la confirmación de la persona:
//   · Git: un commit local con la lista de ficheros que se enseña (`versioning.rs`).
//   · Lore en UEFN: a través del editor abierto (`ValkyrieRevisionControl`). Epic pide no usar `lore.exe` con el
//     proyecto abierto, así que la app no lo usa nunca.

import { t, getLanguage } from '../ai/i18nBridge.js';
import { button, el } from '../app/dom.js';

const TOOLSET = 'ValkyrieEditor.ValkyrieRevisionControl';
const STATUS_TIMEOUT = 10;
/** Guardar una versión sube los ficheros: un proyecto grande tarda varios minutos. */
const CHECK_IN_TIMEOUT = 900;
const MAX_LISTED = 200;
const MUTED_KEY = 'dbv.versionReminder.muted';

const samePath = (a, b) => Boolean(a && b) && String(a).replace(/\\/g, '/').toLowerCase() === String(b).replace(/\\/g, '/').toLowerCase();
const providerName = (value) => (/^(none|ninguno)?$/i.test(String(value ?? '').trim()) ? null : String(value).trim());

/** El error de una llamada al editor, también si lo dio la propia herramienta; `null` si fue bien. */
function toolError(result) {
  if (!result.ok) return result.error.message;
  return result.value?.isError ? result.value.text : null;
}

/** ¿UEFN perdió la sesión de Epic? Le pasa tras muchas horas abierto, o al entrar con la cuenta en otro sitio. */
export const isLoggedOut = (error) => /not logged in|login expired|authentication credentials|authorization header/i.test(String(error ?? ''));

/**
 * Estado del control de versiones. `live` es lo que dice UEFN, solo si ESE proyecto es el conectado.
 * @returns {Promise<object|null>} `null` si no se pudo leer.
 * @spec REQ-147
 */
export async function readVersioning(api, project, connection) {
  const disk = await api.projectVersioning(project);
  if (!disk.ok || !disk.value) return null;
  let live = null;
  if (disk.value.uefn && connection?.status === 'online' && connection.uefn && samePath(connection.projectPath, project)) {
    const result = await api.unrealCallTool(connection.endpoint, TOOLSET, 'GetRevisionControlStatus', {}, STATUS_TIMEOUT);
    const value = toolError(result) ? null : result.value?.value;
    if (value && typeof value === 'object' && 'activeProvider' in value) {
      live = {
        provider: providerName(value.activeProvider) ?? providerName(value.userProvider),
        connected: Boolean(value.bConnected),
        pending: Boolean(value.bHasChangesToCheckIn),
        manageable: value.bProjectRevisionControlEnabled !== false,
      };
    }
  }
  return { ...disk.value, live };
}

/**
 * Qué hay y qué se puede hacer. `kind`: `git`, `editor` (Lore, Perforce…), `none` o `unknown`.
 * `save`: `git` o `editor` si hay algo que guardar desde la app; si no, `null`.
 * @spec REQ-147
 */
export function versioningSummary(state) {
  const provider = state.live ? state.live.provider : state.provider;
  let kind = 'unknown';
  if (provider) kind = 'editor';
  else if (state.git) kind = 'git';
  else if (state.known || state.live) kind = 'none';
  let save = null;
  if (kind === 'editor' && state.live?.connected && state.live.pending) save = 'editor';
  else if (kind === 'git' && !state.git.problem && state.git.changes.length) save = 'git';
  return { kind, provider: provider ?? null, save, canEnableLore: kind === 'none' && Boolean(state.live?.manageable) };
}

/** «hace 3 horas», en el idioma de la interfaz. */
export function timeAgo(seconds, now = Date.now()) {
  const elapsed = Math.max(0, Math.round(now / 1000 - seconds));
  const units = [['day', 86400], ['hour', 3600], ['minute', 60]];
  const [unit, size] = units.find(([, length]) => elapsed >= length) ?? ['minute', 60];
  return new Intl.RelativeTimeFormat(getLanguage(), { numeric: 'auto' }).format(-Math.floor(elapsed / size), unit);
}

const megabytes = (bytes) => new Intl.NumberFormat(getLanguage(), { maximumFractionDigits: 1 }).format(bytes / (1024 * 1024));

/** Frases que explican el estado, con su tono (`ok`, `warn` o ninguno). */
export function versioningLines(state) {
  const { kind, provider, canEnableLore } = versioningSummary(state);
  const lines = [];
  if (kind === 'git') {
    const { git } = state;
    lines.push({ tone: 'ok', text: t('vcs.git', { branch: git.branch || '—', root: git.root }) });
    if (git.problem) lines.push({ tone: 'warn', text: `${t(`vcs.problem.${git.problem}`)}${git.detail ? ` ${git.detail}` : ''}` });
    else {
      lines.push({ text: git.lastCommit ? t('vcs.gitLast', { when: timeAgo(git.lastCommit) }) : t('vcs.gitNoCommit') });
      lines.push({ text: git.changes.length ? t('vcs.gitPending', { n: String(git.changes.length) }) : t('vcs.allSaved') });
    }
  } else if (kind === 'editor') {
    lines.push({ tone: 'ok', text: t('vcs.provider', { provider }) });
    if (state.git) lines.push({ tone: 'warn', text: t('vcs.two') });
    if (!state.uefn) lines.push({ text: t('vcs.saveInUnreal') });
    else if (!state.live) lines.push({ text: t('vcs.connectToSave') });
    else if (!state.live.connected) lines.push({ tone: 'warn', text: t('vcs.disconnected', { provider }) });
    else lines.push({ text: state.live.pending ? t('vcs.pending') : t('vcs.allSaved') });
  } else if (kind === 'none') {
    let how = 'vcs.howUnreal';
    if (state.uefn) how = canEnableLore ? 'vcs.howLore' : 'vcs.howLoreOffline';
    lines.push({ tone: 'warn', text: t('vcs.none') }, { text: t(how) });
  } else lines.push({ tone: 'warn', text: t('vcs.unknown') });
  return lines;
}

/**
 * Acciones sobre el control de versiones, compartidas por la vista Proyecto y el recordatorio.
 * @param {{api: object, getConnection: () => object|null, toast: Function, confirm: Function, openModal: Function, closeModal: Function}} deps
 */
export function createVersioning(deps) {
  const { api } = deps;
  const read = (project) => readVersioning(api, project, deps.getConnection());

  /** UEFN actúa sobre el proyecto que tiene abierto: se comprueba que es este justo antes de cambiar nada. */
  async function stillOpen(project) {
    const overview = await api.uefnOverview();
    const open = overview.ok ? (overview.value?.projects ?? []).find((p) => p.open) : null;
    const same = samePath(open?.path, project);
    if (!same) deps.toast(t('vcs.otherOpen'), 'error');
    return same;
  }

  async function callEditor(project, tool, args) {
    if (!(await stillOpen(project))) return false;
    const error = toolError(await api.unrealCallTool(deps.getConnection().endpoint, TOOLSET, tool, args, CHECK_IN_TIMEOUT));
    // Con pasos que seguir, una ventana que espera; un aviso que se va solo no da tiempo a leerlos.
    if (isLoggedOut(error)) await deps.confirm({ title: t('vcs.loginTitle'), text: t('vcs.login'), detail: error, choices: [{ key: 'ok', label: t('vcs.understood'), tone: 'primary' }] });
    else if (error) deps.toast(t('vcs.editorError', { error }), 'error');
    return !error;
  }

  /** Guarda una versión con Lore (o el proveedor activo) desde UEFN. La sube. */
  async function saveInEditor(project, provider) {
    const choice = await deps.confirm({ title: t('vcs.saveIn', { provider }), text: t('vcs.saveInConfirm', { provider }), choices: [{ key: 'cancel', label: t('gen.cancel') }, { key: 'save', label: t('vcs.saveNow'), tone: 'primary' }] });
    if (choice !== 'save') return false;
    deps.toast(t('vcs.saving', { provider }));
    const saved = await callEditor(project, 'CheckIn', { description: t('vcs.message') });
    if (saved) deps.toast(t('vcs.savedIn', { provider }));
    return saved;
  }

  /** Enseña los ficheros y, si se acepta, crea el commit. */
  function saveInGit(project, git) {
    return new Promise((resolve) => {
      let accepted = false;
      const shown = git.changes.slice(0, MAX_LISTED);
      const rest = git.changes.length - shown.length;
      const accept = async () => {
        accepted = true;
        deps.closeModal();
        const made = await api.projectCheckpoint(project, git.changes);
        if (made.ok) deps.toast(t('vcs.gitSaved', { commit: made.value.commit, n: String(made.value.files) }));
        else deps.toast(made.error.kind === 'conflict' ? t('vcs.gitChanged') : t('vcs.gitFailed', { error: made.error.message }), 'error');
        resolve(made.ok);
      };
      deps.openModal(
        [
          el('h3', { text: t('vcs.checkpoint') }),
          el('p', { text: t('vcs.gitConfirm', { n: String(git.changes.length), size: megabytes(git.bytes), branch: git.branch }) }),
          el('p', { className: 'hint', text: t('vcs.saveFirst') }),
          git.large.length ? el('p', { className: 'error', text: t('vcs.large', { files: git.large.join(', ') }) }) : null,
          el('pre', { className: 'diff', attrs: { tabindex: '0', 'aria-label': t('vcs.fileList') }, text: [...shown, ...(rest ? [t('vcs.more', { n: String(rest) })] : [])].join('\n') }),
          el('div', { className: 'modal-actions' }, button(t('gen.cancel'), deps.closeModal), button(t('vcs.checkpoint'), accept, 'btn-primary')),
        ],
        { onClose: () => !accepted && resolve(false) },
      );
    });
  }

  /** Guarda una versión por el camino que toque. `true` si quedó guardada. @spec REQ-147 */
  async function save(project) {
    const state = await read(project);
    const summary = state ? versioningSummary(state) : null;
    let saved = false;
    if (summary?.save === 'git') saved = await saveInGit(project, state.git);
    else if (summary?.save === 'editor') saved = await saveInEditor(project, summary.provider);
    else deps.toast(t(summary ? 'vcs.allSaved' : 'vcs.unreadable'), summary ? undefined : 'error');
    return saved;
  }

  /**
   * Activa Lore en el proyecto abierto en UEFN. Con un repositorio nuevo, UEFN 44 sube ya la primera versión (visto en
   * vivo); solo si aún queda algo pendiente se ofrece guardarlo. `true` si el proyecto quedó guardado. @spec REQ-147
   */
  async function enableLore(project) {
    const choice = await deps.confirm({ title: t('vcs.enableLore'), text: t('vcs.enableLoreConfirm'), choices: [{ key: 'cancel', label: t('gen.cancel') }, { key: 'enable', label: t('vcs.enableLore'), tone: 'primary' }] });
    if (choice !== 'enable') return false;
    deps.toast(t('vcs.enabling'));
    const enabled = await callEditor(project, 'SetProjectRevisionControlProvider', { provider: 'Lore' });
    if (!enabled) return false;
    const state = await read(project);
    const live = state?.live;
    if (live?.connected && live.pending) return saveInEditor(project, 'Lore');
    deps.toast(live?.connected ? t('vcs.loreOn') : t('vcs.disconnected', { provider: 'Lore' }), live?.connected ? undefined : 'error');
    return Boolean(live?.connected);
  }

  /** Tarjeta de la vista Proyecto. Se rellena sola: con UEFN ocupado, el estado puede tardar. @spec REQ-147 */
  function card(project) {
    const body = el('div', { className: 'stack', attrs: { 'aria-live': 'polite' } });
    const tones = { ok: 'check-ok', warn: 'check-fail' };
    async function fill() {
      body.replaceChildren(el('p', { className: 'hint', text: t('vcs.checking') }));
      const state = await read(project);
      const summary = state ? versioningSummary(state) : null;
      const act = (work) => async () => {
        await work(project);
        await fill();
      };
      const lines = state ? versioningLines(state) : [{ tone: 'warn', text: t('vcs.unreadable') }];
      const actions = el(
        'div',
        { className: 'row' },
        summary?.save ? button(summary.save === 'git' ? t('vcs.checkpoint') : t('vcs.saveIn', { provider: summary.provider }), act(save), 'btn-primary') : null,
        summary?.canEnableLore ? button(t('vcs.enableLore'), act(enableLore), 'btn-primary') : null,
        button(t('vcs.refresh'), fill, 'btn-ghost'),
      );
      body.replaceChildren(...lines.map((line) => el('p', { className: tones[line.tone] ?? 'hint', text: line.text })), actions);
    }
    fill();
    return el('div', { className: 'card stack versioning-card' }, el('h3', { text: t('vcs.title') }), body);
  }

  return { read, save, enableLore, card };
}

/**
 * Recordatorio antes del primer turno de un agente en cada proyecto (una vez por arranque de la app). Solo habla si
 * hay algo que hacer: sin control de versiones o con cambios sin guardar. Devuelve `false` si el turno no debe salir.
 * @param {{versioning: object, confirm: Function, storage?: Storage}} deps
 * @spec REQ-147
 */
export function createVersionReminder({ versioning, confirm, storage = globalThis.localStorage }) {
  const asked = new Set();
  const muted = () => {
    let list = [];
    try {
      list = JSON.parse(storage?.getItem(MUTED_KEY) ?? '[]');
    } catch {
      list = [];
    }
    return Array.isArray(list) ? list : [];
  };
  const mute = (project) => {
    try {
      storage?.setItem(MUTED_KEY, JSON.stringify([...muted(), project]));
    } catch {
      // Sin almacenamiento local, el aviso vuelve en el próximo arranque.
    }
  };

  return async function beforeAgentTurn(project) {
    if (!project || asked.has(project) || muted().some((p) => samePath(p, project))) return true;
    const state = await versioning.read(project).catch(() => null);
    const summary = state ? versioningSummary(state) : null;
    if (!summary || (summary.kind !== 'none' && !summary.save)) return true;
    let action = null;
    if (summary.save) action = { label: t('vcs.saveAndGo'), run: versioning.save };
    else if (summary.canEnableLore) action = { label: t('vcs.enableLore'), run: versioning.enableLore };
    const choice = await confirm({
      title: t(summary.save ? 'vcs.remindSaveTitle' : 'vcs.remindNoneTitle'),
      text: t(summary.save ? 'vcs.remindSave' : 'vcs.remindNone'),
      choices: [
        { key: 'cancel', label: t('gen.cancel') },
        { key: 'mute', label: t('vcs.mute') },
        { key: 'go', label: t(summary.save ? 'vcs.goUnsaved' : 'vcs.goNone'), ...(action ? {} : { tone: 'primary' }) },
        ...(action ? [{ key: 'act', label: action.label, tone: 'primary' }] : []),
      ],
    });
    let go = choice === 'go' || choice === 'mute';
    if (choice === 'mute') mute(project);
    if (choice === 'act') go = await action.run(project);
    if (go) asked.add(project);
    return go;
  };
}
