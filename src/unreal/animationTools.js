// =============================================================================
// DBV Unreal AI — Herramientas de animaciones a partir de texto para la conversación de la ventana
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-133, REQ-134, REQ-135, REQ-136, REQ-137
//
// Las definiciones vienen de Rust (`animation_tool_specs`) y se ejecutan con `animation_tool_run`: el mismo código que
// usa el `--mcp` (`unreal/animation_tools.rs`). Listar solo lee; lo demás modifica el proyecto y pide aprobación. En la
// 5.8.4 no se ofrece `unreal_generate_animation`: allí se importa, no se genera.

/** Herramientas que solo leen (REQ-12). */
export const ANIMATION_READ_ONLY = new Set(['unreal_list_generated_animations']);

/** ¿Es un editor 5.8 (o anterior), donde no hay Kimodo? */
export const isPre59 = (engineVersion) => /^5\.[0-8](\.|$)/.test(String(engineVersion ?? ''));

/** Respuesta a un intento de generar donde no hay Kimodo, con el camino que sí funciona: el mismo texto que
 * `animation_tools::NO_KIMODO_HERE` en Rust (lo comprueba un test). @spec REQ-134, REQ-137 */
export const NO_KIMODO_HERE = 'Not run: this editor cannot generate animations from text. Kimodo (Epic) only exists in UE 5.9, with the Kimodo and AnimGenOffline plugins enabled («Prepare with Kimodo» in the app) and the editor restarted; UE 5.8 and earlier do not have it. Do not try it with other toolsets or with Python. Tell the user the recommended way: 1) open a UE 5.9 project prepared with Kimodo and generate the animation there (ask the AI, or use Sequencer); 2) the app saves it in its Library as FBX with its metadata; 3) back in this project, import it with unreal_import_animation (the Library id from library_list) or with «Send to Unreal» in the Library tab «Animations»; if no skeleton fits, use unreal_retarget_animation.';

/** ¿Va dirigido a Kimodo o a AnimGenOffline (toolset, herramienta o código Python)? @spec REQ-134 */
export const mentionsKimodo = (text) => /kimodo|animgenoffline/i.test(String(text ?? ''));

/**
 * @param {object} deps
 * @param {object[]} deps.specs Definiciones de Rust.
 * @param {(name: string, args: object) => Promise<{ok: boolean, value?: string, error?: object}>} deps.run
 * @param {(request: object) => Promise<string>} deps.askApproval
 * @param {string} [deps.engineVersion] Versión del editor conectado.
 * @param {(entry: object) => void} [deps.onAction] Registro de acciones.
 */
export function createAnimationTools(deps) {
  const now = deps.now ?? (() => Date.now());
  const offered = (deps.specs ?? []).filter((spec) => !(spec.name === 'unreal_generate_animation' && isPre59(deps.engineVersion)));
  return offered.map((spec) => {
    const asks = !ANIMATION_READ_ONLY.has(spec.name);
    const properties = asks ? { ...spec.inputSchema.properties, purpose: { type: 'string', description: 'One sentence for the user: what this does and why.' } } : spec.inputSchema.properties;
    return {
      name: spec.name,
      description: spec.description,
      parameters: { ...spec.inputSchema, properties, additionalProperties: false },
      label: () => `Animation: ${spec.name.replace('unreal_', '').replace(/_/g, ' ')}`,
      run: async (args = {}) => {
        const { purpose = '', ...rest } = args ?? {};
        const allowed = !asks || ['once', 'always'].includes(await deps.askApproval({ kind: 'tool', toolset: 'Animation', tool: spec.name, args: rest, purpose }));
        if (!allowed) return 'The user DENIED this action. It was not executed.';
        const started = now();
        const result = await deps.run(spec.name, rest);
        deps.onAction?.({ at: started, toolset: 'Animation', tool: spec.name, kind: asks ? 'modify' : 'read', args: rest, ms: now() - started, outcome: result.ok ? 'ok' : 'error' });
        return result.ok ? result.value : `error: ${result.error?.message ?? result.error}`;
      },
    };
  });
}
