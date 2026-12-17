// =============================================================================
// DBV Unreal AI — Tests: recorte con proporción fija y lista de tomas
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { describe, expect, it } from 'vitest';
import { arrowStep, canFit, clampPlacement, initialCrop, initialPlacement, moveCrop, parseShots, resizeCrop } from '../../src/unreal/cropBox.js';

const horizontal = { width: 1920, height: 1080 };
const vertical = { width: 1440, height: 1920 };

describe('recorte de las imágenes de la ficha (REQ-157)', () => {
  it('empieza con el mayor recorte centrado de la proporción exacta, como Rust', () => {
    // @spec REQ-157
    expect(initialCrop(3840, 2160, horizontal)).toEqual({ x: 0, y: 0, width: 3840, height: 2160 });
    expect(initialCrop(1376, 768, vertical)).toEqual({ x: 400, y: 0, width: 576, height: 768 });
    expect(initialCrop(2400, 1500, horizontal)).toEqual({ x: 0, y: 75, width: 2400, height: 1350 });
  });

  it('nunca amplía: una toma más pequeña que el destino no cabe', () => {
    // @spec REQ-157
    // Como mucho un 1 % (decidido por el usuario el 2026-12-17): 1915×1070 vale, 1880×1058 no.
    expect(canFit(1915, 1070, horizontal)).toBe(true);
    expect(canFit(1880, 1058, horizontal)).toBe(false);
    expect(canFit(3840, 2160, horizontal)).toBe(true);
  });

  it('mover y cambiar el tamaño no saca el recorte ni baja del destino', () => {
    // @spec REQ-157
    const start = initialCrop(3840, 2160, vertical);
    expect(moveCrop(start, -5000, 0, 3840, 2160).x).toBe(0);
    expect(moveCrop(start, 5000, 0, 3840, 2160).x).toBe(3840 - start.width);
    const small = resizeCrop(start, 10, vertical, 3840, 2160);
    // Hasta un 1 % por debajo del destino (1440×1920).
    expect(small).toMatchObject({ width: 1426, height: 1901 });
    const wide = resizeCrop(initialCrop(3840, 2160, horizontal), 10, horizontal, 3840, 2160);
    expect(wide).toMatchObject({ width: 1903, height: 1070 });
    expect(canFit(wide.width, wide.height, horizontal)).toBe(true);
    const big = resizeCrop(small, 99999, vertical, 3840, 2160);
    expect(big).toMatchObject({ width: start.width, height: start.height });
    expect(big.y).toBe(0);
  });

  it('las flechas mueven un 1 %, o un 10 % con Mayúsculas', () => {
    // @spec REQ-157
    const crop = { x: 0, y: 0, width: 2000, height: 1000 };
    expect(arrowStep('ArrowRight', false, crop)).toEqual([20, 0]);
    expect(arrowStep('ArrowUp', true, crop)).toEqual([0, -100]);
    expect(arrowStep('Enter', false, crop)).toBeNull();
  });

  it('el logotipo va centrado abajo por defecto y nunca pasa de su tamaño ni se sale', () => {
    // @spec REQ-157
    expect(initialPlacement(horizontal, { width: 1440, height: 608 })).toEqual({ x: 480, y: 585, width: 960 });
    expect(clampPlacement({ x: 1800, y: 2000, width: 5000 }, horizontal, { width: 1440, height: 608 })).toEqual({ x: 480, y: 472, width: 1440 });
  });

  it('lee la lista de tomas con lo ya capturado', () => {
    // @spec REQ-157
    const shots = parseShots('# Tomas\n- [x] Salida desde la cumbre\n- [ ] Salto del puente\r\n* [X] Meta\nTexto suelto\n');
    expect(shots).toEqual([{ done: true, text: 'Salida desde la cumbre' }, { done: false, text: 'Salto del puente' }, { done: true, text: 'Meta' }]);
  });
});
