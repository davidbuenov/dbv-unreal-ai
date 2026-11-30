// =============================================================================
// DBV Unreal AI — Tests de las animaciones en la Biblioteca y en la conversación de la ventana
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { describe, expect, it, vi } from 'vitest';
import { animationDetails, filterEntriesByTab } from '../../src/app/libraryView.js';
import { ANIMATION_READ_ONLY, createAnimationTools, isPre59 } from '../../src/unreal/animationTools.js';
import { animationPrompt, unrealPrompt } from '../../src/unreal/unrealTools.js';

const kimodo = {
  id: 'a-1',
  name: 'Saludo',
  kind: 'animation',
  provider: 'kimodo',
  prompt: 'A person walks forward and waves with the right hand.',
  files: ['Saludo.fbx', 'animation_metadata.json'],
  parameters: { frames: 150, fps: 30, duration_s: 5, skeleton_name: 'SK_Mannequin', engine_version: '5.9.0-60738873+++UE5+Release-5.9', seed: 9, model: 'Kimodo-SOMA-RP-v1.1' },
};
const tripoRig = { id: 'r-1', name: 'Pirata', kind: 'rig', provider: 'tripo', files: ['rig.glb'], parameters: {} };
const sound = { id: 's-1', name: 'Puerta', kind: 'sound', provider: 'local', files: ['a.wav'], parameters: {} };

const specs = ['unreal_generate_animation', 'unreal_list_generated_animations', 'unreal_export_animation', 'unreal_import_animation', 'unreal_retarget_animation'].map((name) => ({
  name,
  description: name,
  inputSchema: { type: 'object', properties: { id: { type: 'string' } }, required: [] },
}));

describe('Animaciones en la Biblioteca (REQ-137)', () => {
  it('la pestaña «Animaciones» solo muestra animaciones @spec REQ-137', () => {
    expect(filterEntriesByTab([kimodo, tripoRig, sound], 'animations').map((e) => e.id)).toEqual(['a-1']);
  });

  it('los detalles dicen duración, esqueleto, motor, semilla y modelo; sin metadatos de Kimodo, nada @spec REQ-137', () => {
    expect(animationDetails(kimodo)).toBe('5 s · SK_Mannequin · UE 5.9.0 · seed 9 · Kimodo-SOMA-RP-v1.1');
    expect(animationDetails({ kind: 'animation', parameters: {} })).toBeNull();
    expect(animationDetails(sound)).toBeNull();
  });
});

describe('Herramientas de animación en la conversación (REQ-137)', () => {
  it('en la 5.8.4 no se ofrece generar; en la 5.9 sí @spec REQ-137', () => {
    const run = vi.fn();
    const askApproval = vi.fn();
    const ue58 = createAnimationTools({ specs, run, askApproval, engineVersion: '5.8.4' }).map((t) => t.name);
    expect(ue58).not.toContain('unreal_generate_animation');
    expect(ue58).toContain('unreal_import_animation');
    expect(createAnimationTools({ specs, run, askApproval, engineVersion: '5.9.0' }).map((t) => t.name)).toContain('unreal_generate_animation');
    expect(isPre59('5.8.4-58902052+++UE5+Release-5.8')).toBe(true);
    expect(isPre59('5.9.0-60738873+++UE5+Release-5.9')).toBe(false);
  });

  it('listar no pide aprobación; importar sí, y si se deniega no se ejecuta @spec REQ-133, REQ-135', async () => {
    const run = vi.fn(async () => ({ ok: true, value: 'done' }));
    const askApproval = vi.fn(async () => 'deny');
    const tools = createAnimationTools({ specs, run, askApproval, engineVersion: '5.9.0' });
    const list = tools.find((t) => t.name === 'unreal_list_generated_animations');
    expect(await list.run({})).toBe('done');
    expect(askApproval).not.toHaveBeenCalled();
    expect(ANIMATION_READ_ONLY.has('unreal_list_generated_animations')).toBe(true);
    const imported = tools.find((t) => t.name === 'unreal_import_animation');
    expect(await imported.run({ id: 'a-1', purpose: 'probarla en Manny' })).toContain('DENIED');
    expect(run).toHaveBeenCalledTimes(1);
    expect(askApproval).toHaveBeenCalledWith(expect.objectContaining({ tool: 'unreal_import_animation', purpose: 'probarla en Manny' }));
  });
});

describe('Guía de animaciones para la IA (REQ-137)', () => {
  it('en la 5.9 explica cómo escribir el texto y que hay que GRABAR para revisar @spec REQ-137', () => {
    const text = animationPrompt('5.9.0');
    expect(text).toContain('unreal_generate_animation');
    expect(text).toMatch(/English and in third person/);
    expect(text).toMatch(/duration_s/);
    expect(text).toMatch(/RECORD the viewport/);
    expect(text).toMatch(/Never ask the user for the Hugging Face token/);
    expect(unrealPrompt({ engineVersion: '5.9.0', agent: true })).toContain(text);
  });

  it('en la 5.8.4 dice que no se genera allí y propone importar @spec REQ-137', () => {
    const text = animationPrompt('5.8.4');
    expect(text).toMatch(/do not try to generate/);
    expect(text).toContain('unreal_import_animation');
    expect(text).not.toMatch(/use unreal_generate_animation/);
    expect(text).toMatch(/no Kimodo or AnimGenOffline toolset to call/);
    expect(text).toMatch(/Library id from library_list \(not the name\)/);
  });
});
