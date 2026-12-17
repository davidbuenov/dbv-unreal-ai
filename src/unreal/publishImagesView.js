// =============================================================================
// DBV Unreal AI — Imágenes de la ficha en la vista «Preparar publicación»
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-157
//
// La parte de imágenes de la vista de publicación (DESIGN.md, 2026-12-15):
//   · La lista de tomas que escribe la IA (`publish/capturas.md`), con lo ya capturado marcado, y «Capturar la vista
//     del editor», que avisa de que el editor no enseña la partida.
//   · La tabla de imágenes del Creator Portal con su estado (icono y texto).
//   · El recorte con vista previa: proporción fija, se arrastra o se mueve con las flechas (Mayúsculas, más rápido) y
//     se cambia de tamaño sin bajar del destino. La horizontal se ve también a unos 320 px, como en Discover.
//   · El logotipo sobre la horizontal y la vertical, con su posición y tamaño.
//   · Guardar llama a `uefn_publish_fit_image`, que vuelve a comprobarlo todo en Rust.
// Los criterios de la miniatura vienen de la guía de Nikola Adamovic, que se cita.

import { t } from '../ai/i18nBridge.js';
import { button, el } from '../app/dom.js';
import { arrowStep, canFit, clampPlacement, initialCrop, initialPlacement, moveCrop, parseShots, resizeCrop } from './cropBox.js';

/** Ancho máximo de la vista previa en pantalla. */
const PREVIEW = 640;
/** Ancho aproximado de una tarjeta de Discover (sin verificar, REQ-157). */
export const DISCOVER_WIDTH = 320;
const ICON = { ok: '✓', warning: '!', missing: '✗', optional: '–' };
const STATUS_CLASS = { ok: 'check-ok', warning: 'check-warn', missing: 'check-fail', optional: 'check-off' };

/**
 * @param {{path: string}} project
 * @param {{api: object, endpoint: () => object | null, toast: Function, askAi: (text: string) => void, fileUrl?: (path: string) => string}} deps
 */
export function createImagesSection(project, deps) {
  const node = el('div', { className: 'stack publish-images' });
  const fileUrl = deps.fileUrl ?? ((path) => window.__TAURI__?.core?.convertFileSrc?.(path) ?? path);
  const state = { root: '', report: null, shots: [], editing: null };

  const files = () => {
    const report = state.report;
    if (!report) return [];
    return [...report.captures, ...report.unmatched.map((u) => u.file), ...report.images.filter((i) => i.file && !i.kind.logoOver).map((i) => i.file)];
  };
  const url = (file) => fileUrl(`${state.root}/${file}`);
  const imageOf = (id) => state.report?.images.find((i) => i.kind.id === id);

  async function load() {
    const [checked, shots] = await Promise.all([deps.api.uefnPublishImagesCheck(project.path), deps.api.uefnPublishReadMd(project.path, 'capturas.md')]);
    state.root = checked.ok ? checked.value.root : '';
    state.report = checked.ok ? checked.value.report : null;
    state.shots = shots.ok ? parseShots(shots.value) : [];
    render();
  }

  async function runTool(name, args) {
    const target = deps.endpoint();
    if (!target) return deps.toast(t('publish.notConnected'), 'error');
    const result = await deps.api.uefnPublishRun(target, project.path, name, args);
    deps.toast(result.ok ? result.value : result.error.message, result.ok ? undefined : 'error');
    if (result.ok) {
      state.editing = null;
      await load();
    }
  }

  /** Arrastrar con el puntero: `onMove(dx, dy)` en píxeles de pantalla. */
  function draggable(target, onMove) {
    let last = null;
    target.addEventListener('pointerdown', (event) => {
      last = { x: event.clientX, y: event.clientY };
      target.setPointerCapture?.(event.pointerId);
    });
    target.addEventListener('pointermove', (event) => {
      if (!last) return;
      onMove(event.clientX - last.x, event.clientY - last.y);
      last = { x: event.clientX, y: event.clientY };
    });
    target.addEventListener('pointerup', () => { last = null; });
  }

  function cropEditor(kind) {
    const edit = state.editing;
    const source = files().find((f) => f.file === edit.source) ?? null;
    const sources = el('select', { attrs: { 'aria-label': t('publish.img.source') }, on: { change: (event) => { state.editing = { kind: kind.id, source: event.target.value, crop: null }; render(); } } }, el('option', { text: t('publish.img.chooseSource'), attrs: { value: '' } }), files().map((f) => el('option', { text: `${f.file} (${f.width}×${f.height})`, attrs: { value: f.file, ...(f.file === edit.source ? { selected: '' } : {}) } })));
    const parts = [el('label', {}, t('publish.img.source'), sources)];
    if (source && !canFit(source.width, source.height, kind)) parts.push(el('p', { className: 'warning', attrs: { role: 'alert' }, text: t('publish.img.tooSmall', { width: String(source.width), height: String(source.height), target: `${kind.width}×${kind.height}` }) }));
    else if (source) {
      edit.crop ??= initialCrop(source.width, source.height, kind);
      const scale = Math.min(PREVIEW, source.width) / source.width;
      const box = el('div', { className: 'crop-box', attrs: { tabindex: '0', role: 'group', 'aria-label': t('publish.img.cropHelp') } });
      const place = () => Object.assign(box.style, { left: `${edit.crop.x * scale}px`, top: `${edit.crop.y * scale}px`, width: `${edit.crop.width * scale}px`, height: `${edit.crop.height * scale}px` });
      const update = (crop) => {
        edit.crop = crop;
        place();
        discover?.replaceWith((discover = discoverPreview(url(source.file), source, crop)));
        size.textContent = t('publish.img.cropSize', { width: String(crop.width), height: String(crop.height) });
      };
      place();
      box.addEventListener('keydown', (event) => {
        const step = arrowStep(event.key, event.shiftKey, edit.crop);
        if (!step) return;
        event.preventDefault();
        update(moveCrop(edit.crop, step[0], step[1], source.width, source.height));
      });
      draggable(box, (dx, dy) => update(moveCrop(edit.crop, dx / scale, dy / scale, source.width, source.height)));
      const largest = initialCrop(source.width, source.height, kind).width;
      const zoom = el('input', { attrs: { type: 'range', min: String(kind.width), max: String(largest), value: String(edit.crop.width), 'aria-label': t('publish.img.zoom') }, on: { input: (event) => update(resizeCrop(edit.crop, Number(event.target.value), kind, source.width, source.height)) } });
      const size = el('span', { className: 'hint', text: t('publish.img.cropSize', { width: String(edit.crop.width), height: String(edit.crop.height) }) });
      let discover = kind.id === 'horizontal' ? discoverPreview(url(source.file), source, edit.crop) : null;
      parts.push(
        el('div', { className: 'crop-stage', attrs: { style: `width:${source.width * scale}px;height:${source.height * scale}px` } }, el('img', { attrs: { src: url(source.file), alt: source.file, width: String(Math.round(source.width * scale)), draggable: 'false' } }), box),
        el('label', {}, t('publish.img.zoom'), zoom),
        size,
        discover,
        el('div', { className: 'row' }, button(t('publish.img.save'), () => runTool('uefn_publish_fit_image', { kind: kind.id, source: source.file, crop: edit.crop }), 'btn-primary'), button(t('gen.cancel'), () => { state.editing = null; render(); }, 'btn-ghost')),
      );
    }
    return el('div', { className: 'stack crop-editor' }, el('strong', { text: t('publish.img.preparing', { kind: t(`publish.img.kind.${kind.id}`), size: `${kind.width}×${kind.height}` }) }), ...parts);
  }

  /** La horizontal recortada a unos 320 px, como una tarjeta de Discover. */
  function discoverPreview(src, source, crop) {
    const scale = DISCOVER_WIDTH / crop.width;
    const card = el('div', { className: 'discover-card', attrs: { role: 'img', 'aria-label': t('publish.img.discover'), style: `width:${DISCOVER_WIDTH}px;height:${Math.round(crop.height * scale)}px;background-image:url("${src}");background-size:${Math.round(source.width * scale)}px ${Math.round(source.height * scale)}px;background-position:-${Math.round(crop.x * scale)}px -${Math.round(crop.y * scale)}px` } });
    return el('div', { className: 'stack' }, el('span', { className: 'hint', text: t('publish.img.discover') }), card);
  }

  function logoEditor(kind) {
    const base = imageOf(kind.logoOver);
    const logo = imageOf('logotipo');
    const ready = base?.status === 'ok' && logo?.status === 'ok';
    if (!ready) return el('div', { className: 'stack crop-editor' }, el('p', { className: 'warning', text: t('publish.img.logoNeeds', { base: t(`publish.img.kind.${kind.logoOver}`) }) }), button(t('gen.cancel'), () => { state.editing = null; render(); }, 'btn-ghost'));
    const edit = state.editing;
    const size = { width: base.kind.width, height: base.kind.height };
    const logoSize = { width: logo.file.width, height: logo.file.height };
    edit.place ??= initialPlacement(size, logoSize);
    const scale = Math.min(PREVIEW, size.width) / size.width;
    const mark = el('img', { className: 'logo-box', attrs: { src: url(logo.file.file), alt: t('publish.img.kind.logotipo'), tabindex: '0', draggable: 'false' } });
    const place = () => Object.assign(mark.style, { left: `${edit.place.x * scale}px`, top: `${edit.place.y * scale}px`, width: `${edit.place.width * scale}px` });
    const update = (next) => {
      edit.place = clampPlacement(next, size, logoSize);
      place();
    };
    place();
    mark.addEventListener('keydown', (event) => {
      const step = arrowStep(event.key, event.shiftKey, { width: size.width, height: size.height });
      if (!step) return;
      event.preventDefault();
      update({ ...edit.place, x: edit.place.x + step[0], y: edit.place.y + step[1] });
    });
    draggable(mark, (dx, dy) => update({ ...edit.place, x: edit.place.x + dx / scale, y: edit.place.y + dy / scale }));
    const width = el('input', { attrs: { type: 'range', min: '64', max: String(Math.min(logoSize.width, size.width)), value: String(edit.place.width), 'aria-label': t('publish.img.logoWidth') }, on: { input: (event) => update({ ...edit.place, width: Number(event.target.value) }) } });
    return el(
      'div',
      { className: 'stack crop-editor' },
      el('strong', { text: t('publish.img.preparing', { kind: t(`publish.img.kind.${kind.id}`), size: `${kind.width}×${kind.height}` }) }),
      el('div', { className: 'crop-stage', attrs: { style: `width:${size.width * scale}px;height:${size.height * scale}px` } }, el('img', { attrs: { src: url(base.file.file), alt: base.file.file, width: String(Math.round(size.width * scale)), draggable: 'false' } }), mark),
      el('label', {}, t('publish.img.logoWidth'), width),
      el('div', { className: 'row' }, button(t('publish.img.save'), () => runTool('uefn_publish_fit_image', { kind: kind.id, logo: edit.place }), 'btn-primary'), button(t('gen.cancel'), () => { state.editing = null; render(); }, 'btn-ghost')),
    );
  }

  function imageRow(image) {
    const file = image.file ? `${image.file.file} · ${image.file.width}×${image.file.height} · ${(image.file.bytes / 1048576).toFixed(1)} MB` : '';
    const prepare = button(image.kind.logoOver ? t('publish.img.compose') : t('publish.img.prepare'), () => { state.editing = { kind: image.kind.id, source: '', crop: null, place: null }; render(); }, 'btn-ghost');
    return el(
      'li',
      { className: 'check' },
      el('span', { className: STATUS_CLASS[image.status] ?? '', text: ICON[image.status] ?? '?', attrs: { 'aria-hidden': 'true' } }),
      el(
        'div',
        { className: 'stack' },
        el('span', {}, el('strong', { text: `${t(`publish.img.kind.${image.kind.id}`)} · ${image.kind.width}×${image.kind.height}` }), ' · ', el('span', { className: STATUS_CLASS[image.status] ?? '', text: t(`publish.img.status.${image.status}`) })),
        file ? el('span', { className: 'hint mono', text: file }) : null,
        ...image.problems.map((p) => el('span', { className: 'check-fix', text: p, attrs: { lang: 'en' } })),
        el('div', { className: 'row' }, prepare),
      ),
    );
  }

  function render() {
    const report = state.report;
    const criteria = el('details', {}, el('summary', { text: t('publish.img.criteriaTitle') }), el('ul', {}, ['focus', 'contrast', 'small', 'promise', 'true'].map((key) => el('li', { text: t(`publish.img.criteria.${key}`) }))), el('p', { className: 'hint', text: t('publish.guideCredit') }));
    const shots = state.shots.length
      ? el('ul', { className: 'checklist' }, state.shots.map((shot) => el('li', { className: 'check' }, el('span', { className: shot.done ? 'check-ok' : 'check-off', text: shot.done ? '☑' : '☐', attrs: { 'aria-label': shot.done ? t('publish.img.shotDone') : t('publish.img.shotPending') } }), el('span', { text: shot.text }))))
      : el('p', { className: 'hint', text: t('publish.img.noShots') });
    const actions = el(
      'div',
      { className: 'row' },
      button(t('publish.img.askShots'), () => deps.askAi(t('publish.img.askShotsPrompt')), 'btn-ghost'),
      button(t('publish.img.capture'), () => runTool('uefn_publish_capture', {})),
      button(t('publish.img.askLogo'), () => deps.askAi(t('publish.img.askLogoPrompt')), 'btn-ghost'),
    );
    const editing = state.editing ? report?.images.find((i) => i.kind.id === state.editing.kind)?.kind : null;
    const editor = editing ? (editing.logoOver ? logoEditor(editing) : cropEditor(editing)) : null;
    const horizontal = imageOf('horizontal');
    const discover = horizontal?.status === 'ok' && !editing ? discoverPreview(url(horizontal.file.file), horizontal.file, { x: 0, y: 0, width: horizontal.file.width, height: horizontal.file.height }) : null;
    const others = report?.unmatched.length ? el('details', {}, el('summary', { text: t('publish.img.unmatched', { n: String(report.unmatched.length) }) }), el('ul', {}, report.unmatched.map((u) => el('li', { text: `${u.file.file} · ${u.file.width}×${u.file.height}${u.fits.length ? ` · ${t('publish.img.fits', { kinds: u.fits.map((k) => t(`publish.img.kind.${k}`)).join(', ') })}` : ''}` })))) : null;
    node.replaceChildren(
      el('p', { className: 'hint', text: t('publish.img.intro') }),
      criteria,
      el('strong', { text: t('publish.img.shotsTitle') }),
      shots,
      actions,
      el('p', { className: 'hint', text: t('publish.img.captureNote') }),
      report ? el('ul', { className: 'checklist' }, report.images.map(imageRow)) : el('p', { className: 'hint', text: t('publish.loading') }),
      editor,
      discover,
      others,
    );
  }

  render();
  return { node, load, state, render };
}
