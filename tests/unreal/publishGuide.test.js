// =============================================================================
// DBV Unreal AI — Tests: guía de publicación de una isla de UEFN
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { applyAutoMarks, autoMarks, emptyGuide, GUIDE_STEPS, markStep, nextStep, sanitize, stepStates } from '../../src/unreal/publishGuide.js';
import { PUBLISH_LINKS } from '../../src/unreal/publishLinks.js';

describe('guía de publicación (REQ-154)', () => {
  it('los 8 pasos van en el orden de la spec, cada uno con su enlace oficial', () => {
    // @spec REQ-154
    expect(GUIDE_STEPS.map((step) => step.id)).toEqual(['review', 'measure', 'private', 'report', 'account', 'portal', 'release', 'submit']);
    expect(GUIDE_STEPS.filter((step) => step.auto).map((step) => step.id)).toEqual(['review', 'measure']);
    expect(GUIDE_STEPS.find((step) => step.id === 'portal').warning).toBe('versePath');
    for (const step of GUIDE_STEPS) expect(Object.values(PUBLISH_LINKS)).toContain(step.link);
  });

  it('los enlaces de Epic solo viven en publishLinks.js y coinciden con el manual', () => {
    // @spec REQ-154
    const manual = readFileSync('docs/manual/es/11_publicar_isla.typ', 'utf8');
    for (const link of Object.values(PUBLISH_LINKS)) expect(manual).toContain(link);
    const code = readFileSync('src/unreal/publishGuide.js', 'utf8').split('\n').filter((line) => !line.startsWith('//')).join('\n');
    expect(code).not.toMatch(/https?:\/\//);
  });

  it('guarda el progreso y el siguiente paso es el primero que falta', () => {
    // @spec REQ-154
    let guide = emptyGuide();
    expect(nextStep(stepStates(guide, 'a')).id).toBe('review');
    guide = markStep(guide, 'review', true, 'a', 1);
    guide = markStep(guide, 'measure', true, 'a', 2);
    expect(nextStep(stepStates(guide, 'a')).id).toBe('private');
    const saved = JSON.parse(JSON.stringify(guide));
    expect(stepStates(sanitize(saved), 'a').map((s) => s.state).slice(0, 3)).toEqual(['done', 'done', 'pending']);
    expect(markStep(guide, 'unknown', true, 'a')).toBe(guide);
  });

  it('si el proyecto cambia, los pasos 1 a 4 se repiten y los demás no', () => {
    // @spec REQ-154
    let guide = emptyGuide();
    for (const step of GUIDE_STEPS.slice(0, 6)) guide = markStep(guide, step.id, true, 'antes', 1);
    const states = stepStates(guide, 'despues');
    expect(states.map((s) => s.state)).toEqual(['repeat', 'repeat', 'repeat', 'repeat', 'done', 'done', 'pending', 'pending']);
    expect(nextStep(states).id).toBe('review');
  });

  it('no guarda nada que la guía no conozca, como el código de la versión privada', () => {
    // @spec REQ-154
    const raw = { version: 1, code: '1234-5678-9012', account: 'x', steps: { private: { done: true, at: 3, fingerprint: 'a', code: '1234-5678-9012' }, hack: { done: true } } };
    const clean = sanitize(raw);
    expect(JSON.stringify(clean)).not.toContain('1234');
    expect(Object.keys(clean.steps)).toEqual(['private']);
    expect(sanitize({ version: 99, steps: { review: { done: true } } }).steps).toEqual({});
    expect(sanitize(null)).toEqual(emptyGuide());
  });

  it('la app marca sola la revisión sin bloqueos y las medidas leídas', () => {
    // @spec REQ-154
    expect(autoMarks({ checks: [{ status: 'ok' }, { status: 'warning' }] }, { memory: true, profile: true })).toEqual({ review: true, measure: true });
    expect(autoMarks({ checks: [{ status: 'blocks' }] }).review).toBe(false);
    expect(autoMarks({ checks: [], dialogOpen: true }).review).toBe(false);
    expect(autoMarks(null, { memory: true }).measure).toBe(false);
    const guide = applyAutoMarks(emptyGuide(), { review: true, measure: false }, 'h', 5);
    expect(guide.steps.review).toEqual({ done: true, at: 5, fingerprint: 'h' });
    expect(guide.steps.measure).toBeUndefined();
    expect(applyAutoMarks(guide, { review: true, measure: false }, 'h', 9).steps.review.at).toBe(5);
  });
});
