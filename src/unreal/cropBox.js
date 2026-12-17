// =============================================================================
// DBV Unreal AI — Recorte con proporción fija y posición del logotipo
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-157
//
// Las cuentas del recorte de la vista previa, en píxeles de la imagen de origen, las mismas que comprueba
// `publish_images.rs`:
//   · Siempre la proporción del destino y como mucho un 1 % más pequeño que él (`MAX_ENLARGE`, decidido por el
//     usuario el 2026-12-17: capturas de pantalla a las que les faltan unos píxeles).
//   · Mover y cambiar de tamaño no saca el recorte de la imagen.
//   · El logotipo se coloca en píxeles de la imagen final, sin pasar de su tamaño original ni salirse.
// También lee la lista de tomas que escribe la IA (`publish/capturas.md`).

/** Lo más que se amplía una toma, el mismo que `publish_images::MAX_ENLARGE`. */
export const MAX_ENLARGE = 0.01;

/** El lado más pequeño que llega a `target` ampliando como mucho `MAX_ENLARGE`. */
const smallest = (target) => Math.ceil(target / (1 + MAX_ENLARGE));

/** ¿Sale el destino de una imagen de `width`×`height` ampliando como mucho un 1 %? */
export const canFit = (width, height, kind) => {
  const crop = initialCrop(width, height, kind);
  return crop.width >= smallest(kind.width) && crop.height >= smallest(kind.height);
};

/** El mayor recorte centrado con la proporción del destino. */
export function initialCrop(width, height, kind) {
  const wide = width * kind.height > height * kind.width;
  const cropWidth = wide ? Math.floor((height * kind.width) / kind.height) : width;
  const cropHeight = wide ? height : Math.floor((width * kind.height) / kind.width);
  return { x: Math.floor((width - cropWidth) / 2), y: Math.floor((height - cropHeight) / 2), width: cropWidth, height: cropHeight };
}

const clamp = (value, min, max) => Math.min(Math.max(value, min), max);

/** Mueve el recorte `dx`, `dy` píxeles sin salirse de la imagen. */
export function moveCrop(crop, dx, dy, width, height) {
  return { ...crop, x: clamp(Math.round(crop.x + dx), 0, width - crop.width), y: clamp(Math.round(crop.y + dy), 0, height - crop.height) };
}

/** Cambia el ancho del recorte manteniendo la proporción y el centro: entre el destino (menos un 1 %) y el mayor que cabe. */
export function resizeCrop(crop, nextWidth, kind, width, height) {
  const largest = initialCrop(width, height, kind).width;
  // El ancho más pequeño cuyo alto también llega al destino con el 1 %.
  const least = Math.max(smallest(kind.width), Math.ceil((smallest(kind.height) * kind.width) / kind.height));
  const cropWidth = clamp(Math.round(nextWidth), Math.min(least, largest), largest);
  const cropHeight = Math.round((cropWidth * kind.height) / kind.width);
  const centre = { x: crop.x + crop.width / 2, y: crop.y + crop.height / 2 };
  return moveCrop({ x: Math.round(centre.x - cropWidth / 2), y: Math.round(centre.y - cropHeight / 2), width: cropWidth, height: cropHeight }, 0, 0, width, height);
}

/** Lo que mueven las flechas del teclado: 1 % del lado, o 10 % con Mayúsculas. */
export function arrowStep(key, shift, crop) {
  const step = (side) => Math.max(1, Math.round(side * (shift ? 0.1 : 0.01)));
  const moves = { ArrowLeft: [-step(crop.width), 0], ArrowRight: [step(crop.width), 0], ArrowUp: [0, -step(crop.height)], ArrowDown: [0, step(crop.height)] };
  return moves[key] ?? null;
}

/** Dónde va el logotipo si no se dice (igual que `default_placement` en Rust): centrado abajo, a la mitad del ancho. */
export function initialPlacement(base, logo) {
  const width = Math.min(Math.floor(base.width / 2), logo.width);
  const height = Math.floor((logo.height * width) / Math.max(1, logo.width));
  return { x: Math.floor((base.width - width) / 2), y: Math.max(0, base.height - (height + Math.floor(base.height / 12))), width };
}

/** Coloca el logotipo sin pasar de su tamaño original ni salirse de la imagen. */
export function clampPlacement(place, base, logo) {
  const width = clamp(Math.round(place.width), 16, Math.min(logo.width, base.width));
  const height = Math.floor((logo.height * width) / logo.width);
  return { x: clamp(Math.round(place.x), 0, base.width - width), y: clamp(Math.round(place.y), 0, Math.max(0, base.height - height)), width };
}

/**
 * Lista de tomas de `publish/capturas.md`: cada `- [ ]` o `- [x]` es una toma, con el texto que sigue.
 * @param {string} markdown
 * @returns {{done: boolean, text: string}[]}
 */
export function parseShots(markdown) {
  return String(markdown ?? '')
    .replace(/\r/g, '')
    .split('\n')
    .map((line) => /^\s*[-*]\s+\[([ xX])\]\s+(.+)$/.exec(line))
    .filter(Boolean)
    .map((match) => ({ done: match[1].toLowerCase() === 'x', text: match[2].trim() }));
}
