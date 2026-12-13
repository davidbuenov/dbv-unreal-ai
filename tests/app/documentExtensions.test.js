// =============================================================================
// DBV Unreal AI — Tests de las extensiones que puede editar la IA
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { DOCUMENT_EXTENSIONS } from '../../src/ai/paths.js';
import { applyChange, createProposal } from '../../src/ai/proposal.js';

describe('la IA puede proponer todo lo que la regla del proyecto permite @spec REQ-22, REQ-127', () => {
  it('la lista de la interfaz y la de Rust son la misma', () => {
    const rust = readFileSync('src-tauri/src/ai/files.rs', 'utf8');
    const list = /TEXT_EXTENSIONS: \[&str; \d+\] =\s*\[([^\]]+)\]/.exec(rust)[1];
    expect([...list.matchAll(/"(\w+)"/g)].map((m) => m[1])).toEqual(DOCUMENT_EXTENSIONS);
  });

  it('admite el manual en Typst, sus figuras y el código Verse, y sigue sin admitir scripts', async () => {
    const propose = async (path) => (await applyChange(createProposal(), { path, action: 'replace_all', content: 'x' }, async () => null)).ok;
    for (const path of ['dbv-unreal-ai/docs/manual/main.typ', 'docs/manual/images/a.svg', 'docs/manual/settings/a.toml', 'Content/AlpineMX/race_hud.verse', 'Source/Demo/A.inl']) {
      expect(await propose(path), path).toBe(true);
    }
    for (const path of ['docs/manual/build.ps1', 'docs/a.html', 'Content/Map.umap', 'docs/guia.pdf']) expect(await propose(path), path).toBe(false);
  });
});
