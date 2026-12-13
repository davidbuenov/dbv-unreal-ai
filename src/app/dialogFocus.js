// =============================================================================
// DBV Unreal AI — Foco del teclado en los diálogos
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-145
//
// Los diálogos de la app se abren y cierran en muchos sitios quitando o poniendo la clase `hidden`. En lugar de
// repetir la gestión del foco en cada uno, aquí se vigila esa clase: al abrir, el foco entra; con Tab no sale; al
// cerrar, vuelve al botón que lo abrió.

const FOCUSABLE = 'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), summary, [tabindex]:not([tabindex="-1"])';

const isOpen = (overlay) => !overlay.classList.contains('hidden');

/** Controles a los que se llega con Tab, sin los que están dentro de algo oculto. */
function focusables(card) {
  return [...card.querySelectorAll(FOCUSABLE)].filter((node) => !node.closest('.hidden, [hidden]'));
}

/** Gestiona el foco de un diálogo. Devuelve la función que deja de vigilarlo. */
export function manageDialogFocus(overlay) {
  const card = overlay.querySelector('.modal-card');
  let opener = null;
  let wasOpen = isOpen(overlay);
  card.tabIndex = -1;

  function onOpen() {
    // Con un diálogo que enfoca por su cuenta (la confirmación) el foco ya está dentro: no se mueve.
    if (!card.contains(document.activeElement)) card.focus();
  }

  function onClose() {
    const inside = card.contains(document.activeElement) || document.activeElement === document.body;
    if (inside && opener?.isConnected) opener.focus();
    opener = null;
  }

  // El último control enfocado fuera del diálogo es el que lo abre.
  const onFocusIn = (event) => {
    if (!isOpen(overlay) && !overlay.contains(event.target)) opener = event.target;
  };

  const onKeydown = (event) => {
    if (event.key !== 'Tab') return;
    const nodes = focusables(card);
    const edge = event.shiftKey ? nodes[0] : nodes.at(-1);
    const atEdge = document.activeElement === edge || (event.shiftKey && document.activeElement === card);
    if (nodes.length > 0 && !atEdge) return;
    event.preventDefault();
    (event.shiftKey ? nodes.at(-1) : nodes[0])?.focus();
  };

  const observer = new MutationObserver(() => {
    const open = isOpen(overlay);
    if (open === wasOpen) return;
    wasOpen = open;
    if (open) onOpen();
    else onClose();
  });

  observer.observe(overlay, { attributes: true, attributeFilter: ['class'] });
  document.addEventListener('focusin', onFocusIn);
  overlay.addEventListener('keydown', onKeydown);
  return () => {
    observer.disconnect();
    document.removeEventListener('focusin', onFocusIn);
    overlay.removeEventListener('keydown', onKeydown);
  };
}
