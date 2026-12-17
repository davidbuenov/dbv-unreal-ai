// =============================================================================
// DBV Unreal AI — Enlaces oficiales de Epic para publicar una isla de UEFN
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-154
//
// Los enlaces de la guía de publicación, en un solo sitio (R-75: Epic cambia páginas). Son los mismos que cita el
// tema 11 del manual. Si Epic mueve una página, se cambia aquí y en el manual.

const DOCS = 'https://dev.epicgames.com/documentation/en-us/fortnite';

export const PUBLISH_LINKS = Object.freeze({
  publishing: `${DOCS}/publishing-projects-in-unreal-editor-for-fortnite`,
  creatorPortalDocs: `${DOCS}/publishing-from-the-creator-portal-in-fortnite-creative`,
  memory: `${DOCS}/memory-management-in-unreal-editor-for-fortnite`,
  memorySnapshot: 'https://dev.epicgames.com/documentation/fortnite/memory-snapshot-in-unreal-editor-for-fortnite',
  spatialProfiler: `${DOCS}/spatial-profiler-in-unreal-editor-for-fortnite`,
  developerProgram: 'https://dev.epicgames.com/documentation/fortnite/fortnite-developer-program',
  creatorPortal: 'https://create.fortnite.com',
});
