// =============================================================================
// DBV Unreal AI — Vista Biblioteca
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-17, REQ-19, REQ-16, REQ-28, REQ-30, REQ-80, REQ-81, REQ-83, REQ-84
//
// Escenario G: todo lo generado o importado, de cualquier proyecto, con búsqueda. Cada asset dice qué es
// (modelo, rig, animación, imagen) y de cuál sale, y ofrece el paso siguiente: un modelo se riggea, un rig se
// anima, una imagen se convierte en 3D; todo pasa por la tarjeta de coste. Se pueden importar modelos e
// imágenes propios u otra biblioteca entera, y renombrar.

import { t } from '../ai/i18nBridge.js';
import { cutMismatch, listMetahumans, sendToUnreal } from '../unreal/sendToUnreal.js';
import { openExternalUrl } from '../ai/backend.js';
import { safeListingUrl } from './fabCards.js';
import * as api from './backend.js';
import { button, el } from './dom.js';
import { confirmAndLaunch } from './generateView.js';
import { generateThumbnailForEntry, openPreview, viewableFile } from '../generation/preview.js';

/** Extensiones que se pueden importar (`library::MODEL_EXTENSIONS`, `SPLAT_EXTENSIONS`, imágenes, audio y manifiestos World Labs). */
export const IMPORT_EXTENSIONS = ['glb', 'gltf', 'fbx', 'obj', 'usdz', 'spz', 'ply', 'png', 'jpg', 'jpeg', 'webp', 'json', 'wav', 'mp3', 'ogg'];

/** Animaciones que se pueden elegir de una vez (límite de Tripo por tarea). */
export const MAX_ANIMATIONS = 5;

/** Entradas que contienen `query` en el nombre, el prompt, el tipo o el proveedor. */
export function filterEntries(entries, query) {
  const needle = String(query ?? '').trim().toLowerCase();
  return needle ? entries.filter((e) => `${e.name} ${e.prompt} ${e.provider} ${e.kind}`.toLowerCase().includes(needle)) : entries;
}

/** Filtra entradas por pestaña activa: 'all' (todas), 'objects' (modelos, rigs, animaciones, imágenes), o 'worlds' (splats, mundos). */
/**
 * Línea de detalles de una animación de Kimodo (REQ-137): duración, esqueleto, motor de origen, semilla y modelo.
 * `null` si la entrada no trae los metadatos de Kimodo.
 */
export function animationDetails(entry) {
  const p = entry?.kind === 'animation' ? entry.parameters ?? {} : {};
  const seconds = Number(p.duration_s) || (p.frames && p.fps ? p.frames / p.fps : 0);
  const parts = [
    seconds ? `${Math.round(seconds * 10) / 10} s` : null,
    p.skeleton_name ?? null,
    p.engine_version ? `UE ${String(p.engine_version).split('-')[0]}` : null,
    p.seed !== undefined && p.seed !== null ? `seed ${p.seed}` : null,
    p.model ?? null,
  ].filter(Boolean);
  return p.fps || p.model ? parts.join(' · ') : null;
}

export function filterEntriesByTab(entries, tab) {
  let filtered = entries;
  if (tab === 'objects') {
    filtered = entries.filter((e) => ['model', 'rig', 'animation', 'image'].includes(e.kind));
  } else if (tab === 'worlds') {
    filtered = entries.filter((e) => e.kind === 'world' || e.kind === 'splat');
  } else if (tab === 'sounds') {
    filtered = entries.filter((e) => e.kind === 'sound');
  } else if (tab === 'animations') {
    filtered = entries.filter((e) => e.kind === 'animation');
  }
  return filtered;
}

/** ¿El rig se hizo con el modelo v1.0 (101 animaciones)? Igual que `catalog::is_v1_rig`. */
export function isV1Rig(entry) {
  const model = entry?.parameters?.request?.model;
  return !model || String(model).startsWith('v1.0');
}

const GARMENT_ICONS = { top: '👕', pants: '👖', skirt: '👗', dress: '👗', shoes: '👟' };

/**
 * Tipo de una prenda (`top`, `pants`, `skirt`, `dress`, `shoes`) o `null` si el asset no es una prenda. Una entrada
 * antigua con solo `garment_slot` lo recibe como la app: Torso → top, Feet → shoes, Legs → falda si su descripción
 * lo dice y pantalón si no. Igual que `generation::tools::infer_garment_kind`. @spec REQ-84
 */
export function garmentKindOf(entry) {
  const params = entry?.parameters ?? {};
  let kind = null;
  if (params.garment_kind) kind = String(params.garment_kind);
  else if (params.garment_slot === 'Feet') kind = 'shoes';
  else if (params.garment_slot === 'Legs') kind = /skirt|kilt|falda/i.test(`${entry.prompt ?? ''} ${entry.name ?? ''}`) ? 'skirt' : 'pants';
  else if (params.garment_slot) kind = 'top';
  return kind;
}

/** Backend que necesita `sendToUnreal` para el proyecto conectado. */
export function sendBackend(connection) {
  return {
    listToolsets: () => api.unrealListToolsets(connection.endpoint),
    callTool: (toolset, tool, args, timeout) => api.unrealCallTool(connection.endpoint, toolset, tool, args, timeout),
    libraryFilePath: api.libraryFilePath,
    libraryRecordSent: api.libraryRecordSent,
    // REQ-18: sin esto, un mundo enviado desde la ventana no se colocaba a su escala ni alineaba su colisión.
    libraryWorldPlaceCode: api.libraryWorldPlaceCode,
    libraryEpicSplatCode: api.libraryEpicSplatCode,
    // REQ-114: el renderizador de splats elegido en Ajustes; sin poder leerlo, el nuestro.
    splatRenderer: async () => {
      const status = await api.generationStatus();
      return status.ok ? status.value.splatRenderer ?? 'dbv' : 'dbv';
    },
  };
}

/** Cola de generación de miniaturas en segundo plano para modelos 3D sin thumbnail. */
const pendingThumbnailQueue = [];
let thumbnailWorkerActive = false;

async function pumpThumbnailQueue() {
  if (thumbnailWorkerActive) return;
  thumbnailWorkerActive = true;
  while (pendingThumbnailQueue.length > 0) {
    const item = pendingThumbnailQueue.shift();
    if (!item.entry.thumbnail && viewableFile(item.entry)) {
      const saved = await generateThumbnailForEntry(item.entry);
      if (saved) {
        const path = await api.libraryFilePath(item.entry.id, saved);
        if (path.ok && path.value && window.__TAURI__?.core) {
          item.box.replaceChildren(el('img', { attrs: { src: window.__TAURI__.core.convertFileSrc(path.value), alt: item.entry.name } }));
        }
      }
    }
  }
  thumbnailWorkerActive = false;
}

/** Miniatura de un asset (la que trajo el proveedor, o una imagen del propio asset), o su icono. */
export async function assetThumbnail(entry, className = 'asset-thumb') {
  const garmentIcon = garmentKindOf(entry) ? (GARMENT_ICONS[garmentKindOf(entry)] ?? '👕') : null;
  const icon = garmentIcon ?? ({ rig: '🦴', animation: '💃', image: '🖼', world: '🏝️', splat: '🏝️', sound: '🎵' }[entry.kind] ?? '◆');
  const box = el('div', { className, text: icon, style: 'position: relative;' });
  const image = entry.thumbnail ?? (entry.kind === 'image' ? entry.files?.[0] : null);
  if (image) {
    const path = await api.libraryFilePath(entry.id, image);
    if (path.ok && path.value && window.__TAURI__?.core) {
      box.replaceChildren(el('img', { attrs: { src: window.__TAURI__.core.convertFileSrc(path.value), alt: entry.name } }));
      if (entry.kind === 'animation' || entry.kind === 'rig' || garmentIcon) {
        box.append(el('span', { className: 'asset-badge', text: icon, style: 'position: absolute; bottom: 4px; right: 4px; background: rgba(0,0,0,0.6); border-radius: 4px; padding: 1px 4px; font-size: 13px;' }));
      }
    }
  } else if (viewableFile(entry) && entry.kind !== 'animation' && window.__TAURI__?.core) {
    pendingThumbnailQueue.push({ entry, box });
    pumpThumbnailQueue();
  }
  return box;
}

/**
 * @param {HTMLElement} host
 * @param {object} deps `{state, confirm, toast, openModal, closeModal, onLaunched}`.
 */
export function createLibraryView(host, deps) {
  let entries = [];
  let currentTab = 'all';
  let isImporting = false;
  let btnImportFiles = null;
  let btnImportUrl = null;
  let btnImportLibrary = null;

  function setImportButtonsDisabled(disabled) {
    if (btnImportFiles) btnImportFiles.disabled = disabled;
    if (btnImportUrl) btnImportUrl.disabled = disabled;
    if (btnImportLibrary) btnImportLibrary.disabled = disabled;
  }

  const progressLine = el('div', {
    className: 'import-progress hint',
    style: 'display: none; padding: 6px 12px; margin: 4px 0 8px 0; background: var(--bg-tertiary, rgba(0,0,0,0.05)); border-radius: 6px; font-size: 13px; align-items: center; gap: 8px;',
  });

  if (window.__TAURI__?.event?.listen) {
    window.__TAURI__.event.listen('library-import-progress', (event) => {
      const { current, total, name, done } = event.payload || {};
      if (done) {
        progressLine.style.display = 'none';
        isImporting = false;
        setImportButtonsDisabled(false);
      } else if (total > 0) {
        progressLine.style.display = 'flex';
        const msg = `⏳ ${t('lib.importingProgress', { current: String(current), total: String(total), name: name || '' })}`;
        progressLine.textContent = msg;
        deps.toast(msg);
      }
    });
  }

  const search = el('input', { attrs: { type: 'search', placeholder: t('lib.search'), 'aria-label': t('lib.search') } });
  const grid = el('div', { className: 'library-grid' });
  search.addEventListener('input', () => paint());

  /**
   * A quién vestir (REQ-83): la app no elige nunca por su cuenta. Con uno solo sale ya elegido; con varios hay que
   * elegir; sin ninguno solo se importa la prenda. Devuelve la etiqueta, `''` para solo importar o `null` si se cancela.
   */
  /** Elegir el esqueleto de destino cuando varios valen igual. `null` si se cancela. @spec REQ-135 */
  function chooseSkeleton(candidates) {
    return new Promise((resolve) => {
      const pick = (value) => {
        deps.closeModal();
        resolve(value);
      };
      deps.openModal([
        el('h3', { text: t('lib.chooseSkeleton') }),
        el('p', { className: 'hint', text: t('lib.chooseSkeletonWhy') }),
        el('div', { className: 'stack' }, candidates.map((path) => button(path, () => pick(path), 'btn-ghost mono'))),
        el('div', { className: 'modal-actions' }, button(t('gen.cancel'), () => pick(null))),
      ]);
    });
  }

  function chooseMetahuman(entry, found) {
    return new Promise((resolve) => {
      let settled = false;
      const finish = (value) => {
        if (settled) return;
        settled = true;
        resolve(value);
        deps.closeModal();
      };
      const select = el('select', { attrs: { 'aria-label': t('lib.dressWho') } });
      if (found.length > 1) select.append(el('option', { text: t('lib.dressChoose'), attrs: { value: '', disabled: 'disabled', selected: 'selected' } }));
      for (const mh of found) select.append(el('option', { text: `${mh.label}${mh.build ? ` · ${mh.build}` : ''}`, attrs: { value: mh.label } }));
      const equip = button(t('lib.dressGo'), () => finish(select.value), 'btn-primary');
      const cutWarning = el('p', { className: 'check-fail hidden' });
      const refresh = () => {
        equip.disabled = !select.value;
        const chosen = found.find((mh) => mh.label === select.value);
        const mismatch = chosen ? cutMismatch(entry, chosen.build) : null;
        cutWarning.textContent = mismatch ? t('lib.dressCutMismatch', { garment: t(`gen.garmentCut.${mismatch.garment}`), body: mismatch.body === 'female' ? t('lib.bodyFemale') : t('lib.bodyMale') }) : '';
        cutWarning.classList.toggle('hidden', !mismatch);
      };
      select.addEventListener('change', refresh);
      refresh();
      deps.openModal(
        [
          el('h3', { text: t('lib.dressTitle', { name: entry.name }) }),
          el('p', { className: 'hint', text: t('lib.dressHint') }),
          select,
          cutWarning,
          el('div', { className: 'modal-actions' }, button(t('lib.dressImportOnly'), () => finish('')), el('span', { className: 'spacer' }), button(t('gen.cancel'), () => finish(null)), equip),
        ],
        { onClose: () => { if (!settled) { settled = true; resolve(null); } } },
      );
    });
  }

  async function send(entry, statusLine) {
    const connection = deps.state.connection;
    if (connection?.status !== 'online') return deps.toast(t('lib.noProject'), 'error');
    let metahuman = '';
    if (garmentKindOf(entry)) {
      const found = await listMetahumans(sendBackend(connection));
      if (found.ok && found.metahumans.length) {
        const chosen = await chooseMetahuman(entry, found.metahumans);
        if (chosen === null) return null;
        metahuman = chosen;
      } else if (found.ok) {
        deps.toast(t('lib.dressNone'));
      }
    }
    statusLine.textContent = t('lib.sending');
    let result = await sendToUnreal({ backend: sendBackend(connection) }, entry, { project: connection.projectPath, metahuman });
    // Varios esqueletos valen igual para una animación de Kimodo: se pregunta cuál (REQ-135).
    if (!result.ok && result.error === 'chooseSkeleton' && result.choose?.length) {
      const skeleton = await chooseSkeleton(result.choose);
      if (skeleton === null) {
        statusLine.textContent = '';
        return null;
      }
      result = await sendToUnreal({ backend: sendBackend(connection) }, entry, { project: connection.projectPath, skeleton });
    }
    let extra = '';
    if (result.ok && result.equippedSlot) {
      extra = ` · ${t('lib.sentEquipped', { actor: result.actor ?? metahuman, slot: result.equippedSlot })}`;
      if (result.cutMismatch) deps.toast(t('lib.dressCutMismatch', { garment: t(`gen.garmentCut.${result.cutMismatch.garment}`), body: result.cutMismatch.body === 'female' ? t('lib.bodyFemale') : t('lib.bodyMale') }), 'error');
    } else if (result.ok && result.note === 'noMetahumanTarget') {
      extra = ` · ${t('lib.sentNotEquipped')}`;
    } else if (result.ok && result.animations?.length) {
      extra = ` · ${t(result.playing ? 'lib.sentPlaying' : 'lib.sentAnimations', { n: String(result.animations.length) })}`;
    }
    statusLine.textContent = result.ok ? `${t('lib.sent', { path: result.assetPath })}${extra}` : '';
    if (result.note === 'toolsetOutdated') deps.toast(t('lib.toolsetOutdated'), 'error');
    if (result.note === 'epicPluginMissing') deps.toast(t('lib.epicSplatMissing'), 'error');
    if (!result.ok) deps.toast(t(`lib.error.${result.error}`) === `lib.error.${result.error}` ? result.error : t(`lib.error.${result.error}`), 'error');
    return null;
  }

  async function launch(tool, args) {
    const ids = await confirmAndLaunch(deps, tool, args);
    if (ids) deps.onLaunched?.(ids);
  }

  /** Elegir hasta cinco animaciones para un rig, por grupos, y lanzarlas. */
  async function pickAnimations(rig) {
    const presets = await api.generationPresets();
    if (!presets.ok) return deps.toast(presets.error.message, 'error');
    const groups = isV1Rig(rig) ? presets.value.biped : [{ group: 'generic', names: presets.value.generic }];
    const chosen = new Set();
    const counter = el('span', { className: 'hint' });
    const go = button('', async () => {
      deps.closeModal();
      await launch('animate_model', { id: rig.id, animations: [...chosen] });
    }, 'btn-primary');
    const refresh = () => {
      counter.textContent = t('lib.animationsChosen', { n: String(chosen.size), max: String(MAX_ANIMATIONS) });
      go.textContent = t('lib.animateGo', { cost: String(chosen.size * 10) });
      go.disabled = chosen.size === 0;
    };
    const boxes = groups.map(({ group, names }) =>
      el(
        'fieldset',
        { className: 'preset-group' },
        el('legend', { text: t(`lib.presetGroup.${group}`) === `lib.presetGroup.${group}` ? group : t(`lib.presetGroup.${group}`) }),
        ...names.map((name) => {
          const box = el('input', { attrs: { type: 'checkbox', value: name } });
          box.addEventListener('change', () => {
            if (box.checked && chosen.size >= MAX_ANIMATIONS) box.checked = false;
            else if (box.checked) chosen.add(name);
            else chosen.delete(name);
            refresh();
          });
          return el('label', { className: 'preset' }, box, name.replace(/_/g, ' '));
        }),
      ),
    );
    refresh();
    deps.openModal([
      el('h3', { text: t('lib.animateTitle', { name: rig.name }) }),
      el('p', { className: 'hint', text: t(isV1Rig(rig) ? 'lib.animateHintV1' : 'lib.animateHintV3') }),
      el('div', { className: 'preset-list' }, ...boxes),
      el('div', { className: 'modal-actions' }, counter, el('span', { className: 'spacer' }), button(t('gen.cancel'), deps.closeModal), go),
    ]);
    return null;
  }

  async function rename(entry) {
    const input = el('input', { attrs: { type: 'text', value: entry.name, 'aria-label': t('lib.rename') } });
    const save = async () => {
      const renamed = await api.libraryRename(entry.id, input.value);
      if (!renamed.ok) return deps.toast(renamed.error.message, 'error');
      deps.closeModal();
      return render();
    };
    input.addEventListener('keydown', (event) => event.key === 'Enter' && save());
    deps.openModal([el('h3', { text: t('lib.rename') }), input, el('div', { className: 'modal-actions' }, button(t('gen.cancel'), deps.closeModal), button(t('settings.save'), save, 'btn-primary'))]);
    input.select();
  }

  /**
   * «Instalar en este proyecto» de una referencia de Fab (REQ-107): se vuelve a pedir a Fab (las URLs caducan), con
   * las mismas reglas (gratis o tuyo, compatible con el editor). El diálogo de confirmación es la aprobación.
   */
  async function installFab(entry, statusLine) {
    const connection = deps.state.connection;
    const output = entry.output ?? {};
    if (connection?.status !== 'online') {
      statusLine.textContent = t('lib.fabNeedsEditor');
      return;
    }
    const choice = await deps.confirm({ title: t('lib.fabInstall'), text: t('lib.fabInstallConfirm', { name: entry.name, format: output.format ?? '', project: connection.projectName ?? '' }), choices: [{ key: 'install', label: t('fab.install') }, { key: 'cancel', label: t('gen.cancel') }] });
    if (choice !== 'install') return;
    statusLine.textContent = t('fab.installing', { title: entry.name });
    const ran = await api.fabRunTool(connection.endpoint, connection.engineVersion ?? null, 'fab_install', { listing_uid: output.listingUid, asset_format: output.format }, connection.projectPath ?? null);
    const text = ran.ok ? String(ran.value?.text ?? '') : String(ran.error?.message ?? '');
    const failed = !ran.ok || text.startsWith('error');
    const folder = /"folder":"([^"]+)"/.exec(text)?.[1] ?? '';
    statusLine.textContent = failed ? t('fab.installFailed', { title: entry.name, message: text.slice(0, 200) }) : t('fab.installed', { title: entry.name, folder });
    if (!failed) await render();
  }

  /** El paso siguiente que tiene sentido para cada tipo de asset. */
  function nextStep(entry) {
    if (entry.provider === 'fab') return null;
    const steps = {
      model: () => button(t('lib.rig'), () => launch('rig_model', { id: entry.id })),
      rig: () => button(t('lib.animate'), () => pickAnimations(entry)),
      image: () => button(t('lib.imageTo3d'), () => launch('image_to_3d_model', { image: entry.id, name: entry.name })),
    };
    return steps[entry.kind]?.() ?? null;
  }

  async function card(entry) {
    const statusLine = el('div', { className: 'asset-meta', attrs: { 'aria-live': 'polite' } });
    const date = new Date(entry.createdAt * 1000).toLocaleDateString();
    const parent = entry.parent ? entries.find((e) => e.id === entry.parent) : null;
    const kind = t(`lib.kind.${entry.kind}`) === `lib.kind.${entry.kind}` ? entry.kind : t(`lib.kind.${entry.kind}`);
    // Una referencia de Fab no tiene ficheros: se instala pidiéndola a Fab otra vez (REQ-107).
    const isFab = entry.provider === 'fab';
    const fabUrl = isFab ? safeListingUrl(entry.output?.fabUrl) : null;
    const canSend = !isFab && ['model', 'rig', 'animation', 'sound'].includes(entry.kind);
    const hasPreview = viewableFile(entry) || entry.thumbnail;

    let audioPlayer = null;
    if (entry.kind === 'sound' && entry.files?.[0]) {
      const soundPath = await api.libraryFilePath(entry.id, entry.files[0]);
      if (soundPath.ok && soundPath.value && window.__TAURI__?.core) {
        audioPlayer = el('audio', {
          attrs: { controls: '', src: window.__TAURI__.core.convertFileSrc(soundPath.value), preload: 'metadata' },
          style: 'width: 100%; margin-top: 6px; height: 32px;',
        });
      }
    }

    const thumb = await assetThumbnail(entry);
    if (hasPreview) {
      thumb.style.cursor = 'pointer';
      thumb.setAttribute('title', t('preview.open'));
      thumb.addEventListener('click', () => {
        openPreview(entry, {
          openModal: deps.openModal,
          closeModal: deps.closeModal,
          onThumbnail: () => paint(),
          onSend: canSend ? (e) => (deps.closeModal(), send(e, statusLine)) : null,
        });
      });
    }

    return el(
      'article',
      { className: 'asset-card', attrs: { 'data-kind': entry.kind } },
      thumb,
      el(
        'div',
        { className: 'asset-body' },
        el('div', { className: 'asset-name', text: entry.name }),
        el('div', { className: 'asset-meta', text: `${kind}${garmentKindOf(entry) ? ` (${t(`gen.garmentKind.${garmentKindOf(entry)}`)})` : ''} · ${entry.provider} · ${date}${entry.credits ? ` · ${t('lib.credits', { n: String(entry.credits) })}` : ''}` }),
        parent ? el('div', { className: 'asset-meta', text: t('lib.from', { name: parent.name }) }) : null,
        animationDetails(entry) ? el('div', { className: 'asset-meta', text: animationDetails(entry) }) : null,
        animationDetails(entry) && entry.prompt ? el('div', { className: 'asset-meta asset-prompt', text: `“${entry.prompt}”` }) : null,
        isFab ? el('div', { className: 'asset-meta' }, el('span', { className: 'fab-pill fab-pill--ok', text: 'Fab' }), ' ', t('lib.fabReference')) : null,
        isFab && entry.sentTo?.length ? el('div', { className: 'asset-meta', text: t('lib.fabInstalledIn', { n: String(new Set(entry.sentTo.map((s) => s.project)).size) }) }) : null,
        audioPlayer,
        statusLine,
      ),
      el(
        'div',
        { className: 'asset-actions' },
        canSend ? button(t('lib.send'), () => send(entry, statusLine), 'btn-primary') : null,
        animationDetails(entry) && entry.prompt
          ? button(t('lib.copyText'), async () => {
              await navigator.clipboard?.writeText?.(entry.prompt);
              deps.toast(t('lib.copiedText'));
            }, 'btn-ghost')
          : null,
        isFab ? button(t('lib.fabInstall'), () => installFab(entry, statusLine), 'btn-primary') : null,
        fabUrl ? button(t('fab.view'), () => openExternalUrl(fabUrl), 'btn-ghost') : null,
        viewableFile(entry)
          ? button(t('preview.open'), () =>
            openPreview(entry, {
              openModal: deps.openModal,
              closeModal: deps.closeModal,
              onThumbnail: () => paint(),
              onSend: canSend ? (e) => (deps.closeModal(), send(e, statusLine)) : null,
            }),
          )
          : null,
        nextStep(entry),
        button(t('lib.rename'), () => rename(entry), 'btn-ghost'),
        button(t('lib.reveal'), async () => {
          const dir = await api.libraryEntryDir(entry.id);
          if (dir.ok) await window.__TAURI__.opener.revealItemInDir(dir.value);
        }, 'btn-ghost'),
        button(t('lib.remove'), async () => {
          const choice = await deps.confirm({ title: t('lib.remove'), text: t('lib.removeConfirm', { name: entry.name }), choices: [{ key: 'delete', label: t('lib.remove'), tone: 'danger' }, { key: 'cancel', label: t('gen.cancel') }] });
          if (choice !== 'delete') return;
          const removed = await api.libraryRemove(entry.id);
          if (!removed.ok) deps.toast(removed.error.message, 'error');
          await render();
        }, 'btn-ghost btn-danger'),
      ),
    );
  }

  async function importPaths(paths) {
    let result = null;
    if (!paths?.length || isImporting) {
      result = null;
    } else {
      isImporting = true;
      setImportButtonsDisabled(true);
      progressLine.style.display = 'flex';
      progressLine.textContent = `⏳ ${t('lib.importing')}`;
      try {
        const imported = await api.libraryImport(paths.map(String));
        if (!imported.ok) {
          deps.toast(imported.error.message, 'error');
        } else {
          deps.toast(t('lib.imported', { n: String(imported.value.length) }));
          await render();
        }
        result = imported;
      } finally {
        isImporting = false;
        setImportButtonsDisabled(false);
        progressLine.style.display = 'none';
      }
    }
    return result;
  }

  function promptImportUrl() {
    const urlInput = el('input', {
      attrs: {
        type: 'text',
        placeholder: 'https://...',
        'aria-label': t('lib.importUrlTitle'),
        style: 'width: 100%;',
      },
    });
    const nameInput = el('input', {
      attrs: {
        type: 'text',
        placeholder: t('lib.importUrlNamePlaceholder'),
        'aria-label': t('lib.importUrlNamePlaceholder'),
        style: 'width: 100%; margin-top: 8px;',
      },
    });
    const statusLine = el('p', { className: 'hint', style: 'min-height: 18px; margin-top: 6px;' });
    const submitBtn = button(
      t('lib.importUrlSubmit'),
      async () => {
        const url = urlInput.value.trim();
        let finished = false;
        if (!url) {
          return null;
        }
        submitBtn.disabled = true;
        statusLine.textContent = t('lib.importingUrl');
        const res = await api.libraryImportUrl(url, nameInput.value.trim() || null);
        if (!res.ok) {
          submitBtn.disabled = false;
          statusLine.textContent = '';
          deps.toast(res.error.message, 'error');
        } else {
          deps.closeModal();
          deps.toast(t('lib.importedOne', { name: res.value.name }));
          await render();
          finished = true;
        }
        return finished;
      },
      'btn-primary',
    );

    urlInput.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') submitBtn.click();
    });
    nameInput.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') submitBtn.click();
    });

    deps.openModal([
      el('h3', { text: t('lib.importUrlTitle') }),
      el('p', { className: 'hint', text: t('lib.importUrlPrompt') }),
      urlInput,
      nameInput,
      statusLine,
      el('div', { className: 'modal-actions' }, button(t('gen.cancel'), deps.closeModal), submitBtn),
    ]);
    setTimeout(() => urlInput.focus(), 50);
  }

  function createTabs() {
    const updatePressed = () => {
      allBtn.setAttribute('aria-pressed', String(currentTab === 'all'));
      objectsBtn.setAttribute('aria-pressed', String(currentTab === 'objects'));
      worldsBtn.setAttribute('aria-pressed', String(currentTab === 'worlds'));
      soundsBtn.setAttribute('aria-pressed', String(currentTab === 'sounds'));
      animationsBtn.setAttribute('aria-pressed', String(currentTab === 'animations'));
    };
    const switchTab = (tab) => {
      currentTab = tab;
      updatePressed();
      paint();
    };
    const allBtn = button(t('lib.tabAll'), () => switchTab('all'), 'segmented-btn', { 'aria-pressed': String(currentTab === 'all') });
    const objectsBtn = button(t('lib.tabObjects'), () => switchTab('objects'), 'segmented-btn', { 'aria-pressed': String(currentTab === 'objects') });
    const worldsBtn = button(t('lib.tabWorlds'), () => switchTab('worlds'), 'segmented-btn', { 'aria-pressed': String(currentTab === 'worlds') });
    const soundsBtn = button(t('lib.tabSounds'), () => switchTab('sounds'), 'segmented-btn', { 'aria-pressed': String(currentTab === 'sounds') });
    const animationsBtn = button(t('lib.tabAnimations'), () => switchTab('animations'), 'segmented-btn', { 'aria-pressed': String(currentTab === 'animations') });
    return el('div', { className: 'segmented' }, allBtn, objectsBtn, animationsBtn, worldsBtn, soundsBtn);
  }

  async function paint() {
    const tabEntries = filterEntriesByTab(entries, currentTab);
    const shown = filterEntries(tabEntries, search.value);
    grid.replaceChildren(...(await Promise.all(shown.map(card))));
    if (!shown.length) {
      const emptyKey = currentTab === 'objects' ? 'lib.emptyObjects' : currentTab === 'worlds' ? 'lib.emptyWorlds' : currentTab === 'sounds' ? 'lib.emptySounds' : currentTab === 'animations' ? 'lib.emptyAnimations' : 'lib.empty';
      grid.replaceChildren(el('p', { className: 'empty', text: t(emptyKey) }));
    }
  }

  async function render() {
    const [listed, location] = await Promise.all([api.libraryList(), api.libraryLocation()]);
    entries = listed.ok ? listed.value : [];
    const dialog = window.__TAURI__.dialog;
    btnImportFiles = button(t('lib.importFiles'), async () => importPaths(await dialog.open({ multiple: true, filters: [{ name: t('lib.importable'), extensions: IMPORT_EXTENSIONS }] })), '', { title: t('lib.importFilesTooltip') });
    btnImportUrl = button(t('lib.importUrl'), () => promptImportUrl(), '', { title: t('lib.importUrlTooltip') });
    btnImportLibrary = button(t('lib.importLibrary'), async () => {
      const folder = await dialog.open({ directory: true });
      return importPaths(folder ? [folder] : []);
    }, 'btn-ghost', { title: t('lib.importLibraryTooltip') });

    setImportButtonsDisabled(isImporting);

    host.replaceChildren(
      el(
        'div',
        { className: 'view-header' },
        el('h2', { text: t('lib.title') }),
        createTabs(),
        el('span', { className: 'spacer' }),
        search,
        btnImportFiles,
        btnImportUrl,
        btnImportLibrary,
      ),
      progressLine,
      location.ok && location.value ? el('p', { className: 'hint mono', text: t('lib.location', { path: location.value.current }) }) : null,
      grid,
    );
    await paint();
  }

  return { render };
}
