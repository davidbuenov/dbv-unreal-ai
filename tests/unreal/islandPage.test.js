// =============================================================================
// DBV Unreal AI — Tests: ficha de una isla de UEFN
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { describe, expect, it } from 'vitest';
import { attributions, MAX_TAGS, PAGE_TEMPLATE, parsePage } from '../../src/unreal/islandPage.js';

const PAGE = `# Ficha de la isla

## Título
### ES
Carrera en la cumbre
### EN
Summit Race

## Descripción
### ES
Baja la montaña en moto.
Esquiva los saltos.
### EN
Ride down the mountain.

## Género
Carreras

## Etiquetas
### ES
- Carreras
- Vehículos
### EN
- Racing
- Vehicles
- Parkour
- Obby
- Casual

## Instrucciones
### ES
Llega primero a la meta.
`;

describe('ficha de la isla (REQ-155)', () => {
  it('lee cada campo por idioma; un campo sin idiomas vale para los dos', () => {
    // @spec REQ-155
    const { fields, tags } = parsePage(PAGE);
    expect(fields.title).toEqual({ es: 'Carrera en la cumbre', en: 'Summit Race' });
    expect(fields.description.es).toBe('Baja la montaña en moto.\nEsquiva los saltos.');
    expect(fields.genre).toEqual({ es: 'Carreras', en: 'Carreras' });
    expect(tags.es).toEqual(['Carreras', 'Vehículos']);
  });

  it('avisa de más de 4 etiquetas y de lo que falta, sin inventar otros límites', () => {
    // @spec REQ-155
    const { problems } = parsePage(PAGE);
    expect(MAX_TAGS).toBe(4);
    expect(problems).toContainEqual({ field: 'tags', kind: 'tooMany', lang: 'en' });
    expect(problems).toContainEqual({ field: 'instructions', kind: 'missing', lang: 'en' });
    expect(problems.filter((p) => p.field === 'title')).toEqual([]);
    expect(parsePage(`## Title\n${'x'.repeat(500)}`).problems.some((p) => p.field === 'title')).toBe(false);
  });

  it('acepta los encabezados en inglés, las etiquetas por comas y la plantilla que se da a la IA', () => {
    // @spec REQ-155
    const { fields, tags } = parsePage('## Title\nSummit\n## Tags\nRacing, Vehicles\n## How to play\n### English\nRace!\r\n');
    expect(fields.title.en).toBe('Summit');
    expect(tags.en).toEqual(['Racing', 'Vehicles']);
    expect(fields.instructions).toEqual({ es: '', en: 'Race!' });
    expect(parsePage(PAGE_TEMPLATE).problems.filter((p) => p.kind === 'missing')).toEqual([]);
  });

  it('las atribuciones son lo enviado a este proyecto desde la Biblioteca o Fab', () => {
    // @spec REQ-155
    const entries = [
      { name: 'Rocas alpinas', provider: 'fab', output: { sellerName: 'Studio', fabUrl: 'https://www.fab.com/listings/x' }, sentTo: [{ project: 'D:\\Islas\\Test\\Test.uefnproject' }] },
      { name: 'Moto', provider: 'tripo', output: {}, sentTo: [{ project: 'D:/Islas/Test' }] },
      { name: 'Otro', provider: 'fab', output: {}, sentTo: [{ project: 'D:/Islas/Otra/Otra.uefnproject' }] },
      { name: 'Sin enviar', provider: 'tripo', sentTo: [] },
    ];
    expect(attributions(entries, 'D:/Islas/Test/Test.uefnproject')).toEqual([
      { name: 'Rocas alpinas', provider: 'fab', seller: 'Studio', url: 'https://www.fab.com/listings/x' },
      { name: 'Moto', provider: 'tripo', seller: '', url: '' },
    ]);
  });
});
