// =============================================================================
// DBV Unreal AI — Kimodo de Epic (animaciones a partir de texto) en la vista Proyecto
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-132
//
// El estado llega del diagnóstico (`readiness.kimodo`) y, con el proyecto conectado, de la sonda del editor
// (`unreal_kimodo_status`): plugins montados y token. Del token solo se sabe si existe; la app nunca lo pide ni lo
// guarda: vive en los ajustes del plugin de Epic. La guía «Cómo configurar Kimodo» explica los 5 pasos.

import { t } from '../ai/i18nBridge.js';
import { button, el } from './dom.js';

/** Páginas de Hugging Face de la guía. */
export const KIMODO_LINKS = {
  llama: 'https://huggingface.co/meta-llama/Meta-Llama-3-8B-Instruct',
  gated: 'https://huggingface.co/settings/gated-repos',
  kimodo: 'https://huggingface.co/nvidia/Kimodo-SOMA-RP-v1.1',
  tokens: 'https://huggingface.co/settings/tokens',
  nvidiaLicense: 'https://www.nvidia.com/en-us/agreements/enterprise-software/nvidia-open-model-license/',
};

const openUrl = (url) => window.__TAURI__?.opener?.openUrl?.(url);

function link(label, url) {
  return el('a', { text: label, attrs: { href: url, target: '_blank', rel: 'noreferrer' }, on: { click: (event) => { event.preventDefault(); openUrl(url); } } });
}

/** La guía de los 5 pasos (REQ-132), con enlaces que se abren en el navegador y la captura de «Live Updates». */
export function kimodoGuide({ open = false } = {}) {
  const step = (title, ...body) => el('li', {}, el('strong', { text: title }), ...body);
  return el(
    'details',
    { className: 'kimodo-guide', attrs: open ? { open: '' } : {} },
    el('summary', { text: t('kimodo.guide.title') }),
    el(
      'ol',
      { className: 'stack' },
      step(t('kimodo.guide.access'), el('p', { text: t('kimodo.guide.accessHow') }), el('div', { className: 'row' }, link('Meta-Llama-3-8B-Instruct', KIMODO_LINKS.llama), link(t('kimodo.guide.gated'), KIMODO_LINKS.gated), link('Kimodo-SOMA-RP-v1.1', KIMODO_LINKS.kimodo)), el('p', { className: 'hint', text: t('kimodo.guide.pending') })),
      step(t('kimodo.guide.token'), el('p', { text: t('kimodo.guide.tokenHow') }), link(t('kimodo.guide.tokens'), KIMODO_LINKS.tokens)),
      step(t('kimodo.guide.paste'), el('p', { text: t('kimodo.guide.pasteHow') }), el('p', { className: 'hint', text: t('kimodo.guide.never') })),
      step(t('kimodo.guide.live'), el('p', { text: t('kimodo.guide.liveHow') }), el('img', { className: 'guide-shot', attrs: { src: 'assets/help/kimodo-live-updates.png', alt: t('kimodo.guide.liveAlt') } })),
      step(t('kimodo.guide.first'), el('p', { text: t('kimodo.guide.firstHow') }), el('p', { className: 'hint' }, t('kimodo.guide.licenses'), ' ', link('NVIDIA Open Model License', KIMODO_LINKS.nvidiaLicense), ' · ', link('Meta Llama 3', KIMODO_LINKS.llama))),
    ),
  );
}

function check(ok, label, why, pending = false) {
  const mark = pending ? '…' : ok ? '✓' : '✗';
  return el('li', { className: 'check' }, el('span', { className: pending ? 'hint' : ok ? 'check-ok' : 'check-fail', text: mark }), el('div', {}, el('span', { text: label }), ok || !why ? null : el('p', { className: 'check-fix', text: why })));
}

/**
 * Sección Kimodo de la vista Proyecto. En la 5.8.4 queda plegada y explica que allí se importa, no se genera.
 * @param {object} status `KimodoStatus` de Rust (`readiness.kimodo` o `unreal_kimodo_status`).
 * @param {{connected?: boolean, prepare?: () => void}} [actions] `prepare`: abre «Preparar» con la opción de Kimodo.
 */
export function kimodoCard(status, { connected = false, prepare } = {}) {
  const state = status?.state ?? 'not_ue59';
  let card;
  if (state === 'not_ue59') {
    card = el('details', { className: 'card' }, el('summary', { text: t('kimodo.title') }), el('p', { className: 'hint', text: t('kimodo.notUe59') }));
  } else {
    const items = [
      check(Boolean(status.engineHasPlugins), t('kimodo.engine'), t('kimodo.engineWhy')),
      check(Boolean(status.enabled), t('kimodo.enabled'), t('kimodo.enabledWhy')),
      check(status.mounted !== false, t('kimodo.mounted'), t('kimodo.mountedWhy'), status.mounted === null || status.mounted === undefined),
      check(Boolean(status.tokenPresent), t('kimodo.token'), t('kimodo.tokenWhy')),
      check(status.liveUpdates === true, t('kimodo.live'), t('kimodo.liveWhy'), status.liveUpdates === null || status.liveUpdates === undefined),
    ];
    card = el(
      'div',
      { className: 'card stack' },
      el('h3', { text: t('kimodo.title') }),
      el('p', { className: state === 'ready' ? 'check-ok' : 'hint', text: t(`kimodo.state.${state}`) }),
      el('ul', { className: 'checklist' }, items),
      connected ? null : el('p', { className: 'hint', text: t('kimodo.connectToCheck') }),
      state === 'not_enabled' && prepare ? el('div', { className: 'row' }, button(t('kimodo.prepare'), prepare, 'btn-primary')) : null,
      kimodoGuide({ open: state === 'no_token' }),
    );
  }
  return card;
}
