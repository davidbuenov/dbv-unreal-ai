// =============================================================================
// DBV Unreal AI — Guía paso a paso para publicar una isla de UEFN
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-154
//
// Los 8 pasos hasta enviar la isla a revisión, en orden, y su progreso por proyecto (`dbv-unreal-ai/publish/guia.json`,
// que guarda `publish_guide.rs`):
//   · Los pasos 1 y 2 los marca la app con lo que comprueba; los demás, la persona.
//   · Al marcar un paso se guarda la huella del proyecto. Si cambia después, los pasos 1 a 4 se marcan para repetir:
//     la revisión, las medidas, la versión privada y el Publishing Report valen para lo que se subió.
//   · Solo se guarda lo que la guía conoce (id, hecho, fecha y huella). Nada de la cuenta ni el código de la versión
//     privada: `sanitize` descarta cualquier otro campo.
//   · La app y la IA no entran en el Creator Portal ni envían nada: estos pasos solo explican y enlazan.

import { PUBLISH_LINKS } from './publishLinks.js';

export const GUIDE_VERSION = 1;

/** Los pasos de REQ-154, en orden. `auto`: los marca la app; `warning`: aviso destacado antes del paso. */
export const GUIDE_STEPS = Object.freeze([
  { id: 'review', auto: true, link: PUBLISH_LINKS.publishing },
  { id: 'measure', auto: true, link: PUBLISH_LINKS.spatialProfiler },
  { id: 'private', link: PUBLISH_LINKS.publishing },
  { id: 'report', link: PUBLISH_LINKS.publishing },
  { id: 'account', link: PUBLISH_LINKS.developerProgram },
  { id: 'portal', link: PUBLISH_LINKS.creatorPortal, warning: 'versePath' },
  { id: 'release', link: PUBLISH_LINKS.creatorPortalDocs },
  { id: 'submit', link: PUBLISH_LINKS.creatorPortalDocs },
]);

/** Los que dejan de valer si el proyecto cambia después de marcarlos. */
const REPEAT_ON_CHANGE = new Set(['review', 'measure', 'private', 'report']);
const KNOWN = new Set(GUIDE_STEPS.map((step) => step.id));

export const emptyGuide = () => ({ version: GUIDE_VERSION, steps: {} });

/**
 * Lo leído de disco, quedándose solo con lo que la guía conoce. Una guía rota o de otra versión empieza de cero.
 * @param {unknown} raw
 */
export function sanitize(raw) {
  const steps = raw && typeof raw === 'object' && raw.version === GUIDE_VERSION && raw.steps && typeof raw.steps === 'object' ? raw.steps : {};
  const clean = Object.entries(steps)
    .filter(([id, step]) => KNOWN.has(id) && step && typeof step === 'object' && typeof step.done === 'boolean')
    .map(([id, step]) => [id, { done: step.done, at: Number.isFinite(step.at) ? step.at : 0, fingerprint: typeof step.fingerprint === 'string' ? step.fingerprint : '' }]);
  return { version: GUIDE_VERSION, steps: Object.fromEntries(clean) };
}

/**
 * Marca o desmarca un paso con la huella actual. Devuelve una guía nueva.
 * @param {{version: number, steps: object}} guide
 * @param {string} id
 * @param {boolean} done
 * @param {string} fingerprint
 * @param {number} [now]
 */
export function markStep(guide, id, done, fingerprint, now = Date.now()) {
  if (!KNOWN.has(id)) return guide;
  return { version: GUIDE_VERSION, steps: { ...sanitize(guide).steps, [id]: { done: Boolean(done), at: now, fingerprint: String(fingerprint ?? '') } } };
}

/**
 * Estado de cada paso frente a la huella actual: hecho, para repetir (el proyecto cambió) o pendiente.
 * @param {{steps: object}} guide
 * @param {string} fingerprint
 * @returns {{id: string, auto?: boolean, link: string, warning?: string, state: 'done'|'repeat'|'pending'}[]}
 */
export function stepStates(guide, fingerprint) {
  const steps = sanitize(guide).steps;
  return GUIDE_STEPS.map((step) => {
    const saved = steps[step.id];
    const changed = REPEAT_ON_CHANGE.has(step.id) && saved?.done && saved.fingerprint !== fingerprint;
    const state = !saved?.done ? 'pending' : changed ? 'repeat' : 'done';
    return { ...step, state };
  });
}

/** El primer paso que falta (pendiente o para repetir), o `null` si están todos. */
export const nextStep = (states) => states.find((step) => step.state !== 'done') ?? null;

/**
 * Lo que la app puede marcar sola: la revisión sin nada que bloquee y las medidas leídas.
 * @param {{checks?: {status: string}[], dialogOpen?: boolean} | null} review
 * @param {{memory?: boolean, profile?: boolean}} [measured]
 */
export function autoMarks(review, measured = {}) {
  const reviewed = Boolean(review) && !review.dialogOpen && Array.isArray(review.checks) && review.checks.length > 0 && !review.checks.some((check) => check.status === 'blocks');
  return { review: reviewed, measure: Boolean(measured.memory && measured.profile) };
}

/**
 * Aplica las marcas automáticas a la guía (solo cambia las que difieren).
 * @param {{steps: object}} guide
 * @param {{review: boolean, measure: boolean}} marks
 * @param {string} fingerprint
 * @param {number} [now]
 */
export function applyAutoMarks(guide, marks, fingerprint, now = Date.now()) {
  const states = stepStates(guide, fingerprint);
  return Object.entries(marks).reduce((current, [id, done]) => {
    const state = states.find((step) => step.id === id)?.state;
    const same = done ? state === 'done' : state === 'pending';
    return same ? current : markStep(current, id, done, fingerprint, now);
  }, sanitize(guide));
}
