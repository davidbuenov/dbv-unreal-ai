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
//   · Siempre la proporción del destino y nunca más pequeño que él (la app no amplía).
//   · Mover y cambiar de tamaño no saca el recorte de la imagen.
//   · El logotipo se coloca en píxeles de la imagen final, sin pasar de su tamaño original ni salirse.
// También lee la lista de tomas que escribe la IA (`publish/capturas.md`).

/** ¿Cabe el destino en una imagen de `width`×`height` sin ampliar? */
export const canFit = (width, height, kind) => width >= kind.width && height >= kind.height;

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

/** Cambia el ancho del recorte manteniendo la proporción y el centro: entre el tamaño del destino y el mayor que cabe. */
export function resizeCrop(crop, nextWidth, kind, width, height) {
  const largest = initialCrop(width, height, kind).width;
  const cropWidth = clamp(Math.round(nextWidth), Math.min(kind.width, largest), largest);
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
