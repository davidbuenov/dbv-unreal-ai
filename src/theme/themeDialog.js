// =============================================================================
// dbv-tauri-starter — Menú «Temas y colores»: diálogo y botones rápidos
// Copyright (c) 2026 David Bueno Vallejo
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// CANÓNICO: se cambia en dbv-tauri-starter y se lleva a cada app con `scripts/sync-ai.mjs`.
// Pinta el diálogo completo y los tres botones rápidos de la cabecera. La app solo tiene que decir dónde van los
// botones y llamar a `open()` desde su menú. La lógica está en `themes.js`. El DOM se construye con `textContent`,
// nunca con `innerHTML`.
(function (root) {
  'use strict';

  var Themes = root.DBVThemes;
  var Strings = root.DBVThemeStrings;
  var MIN_CONTRAST = 4.5;
  var ARROWS = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 };

  function el(tag, className, text) {
    var node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
  }

  function button(className, text, onClick) {
    var node = el('button', className, text);
    node.type = 'button';
    node.addEventListener('click', onClick);
    return node;
  }

  /**
   * @param {{getLang: function(): string, quickHost?: HTMLElement, onOpen?: function, onClose?: function}} options
   * @returns {{open: function(): void, close: function(): void, isOpen: function(): boolean, render: function(): void}}
   */
  function create(options) {
    var quickHost = options.quickHost || null;
    var overlay = null;
    var body = null;
    var title = null;
    var closeButton = null;
    var returnFocus = null;
    // Mientras se elige un color no se reconstruye el diálogo: el selector del sistema se cerraría.
    var picking = false;

    function t(key, vars) { return Strings.text(options.getLang(), key, vars); }

    function name(id) {
      var theme = Themes.describe(id);
      return theme.icon + ' ' + t(theme.nameKey);
    }

    // ─── Botones rápidos ─────────────────────────────────────────────────────
    function renderQuick() {
      if (!quickHost) return;
      quickHost.classList.add('dbv-theme-quick');
      quickHost.setAttribute('role', 'group');
      quickHost.setAttribute('aria-label', t('quickGroup'));
      keepFocus(quickHost, function () {
        quickHost.replaceChildren.apply(quickHost, Themes.getSlots().map(function (id, index) {
          var theme = Themes.describe(id);
          var node = button('dbv-theme-quick__btn', theme.icon, function () { Themes.setTheme(id); });
          node.dataset.focusKey = 'quick-' + index;
          node.title = t(theme.nameKey);
          node.setAttribute('aria-label', t(theme.nameKey));
          node.setAttribute('aria-pressed', String(id === Themes.getTheme()));
          return node;
        }));
      });
    }

    /** Reconstruye `container` y devuelve el foco al control equivalente. */
    function keepFocus(container, rebuild) {
      var active = document.activeElement;
      var key = active && container.contains(active) ? active.dataset.focusKey : null;
      rebuild();
      var target = key ? container.querySelector('[data-focus-key="' + key + '"]') : null;
      if (target) target.focus();
    }

    // ─── Secciones del diálogo ───────────────────────────────────────────────
    function section(titleKey) {
      var node = el('section', 'dbv-theme__section');
      node.append(el('h3', 'dbv-theme__heading', t(titleKey)));
      return node;
    }

    /** Tarjetas: un grupo de radio que se recorre con las flechas. */
    function cards() {
      var node = section('curatedHeading');
      var grid = el('div', 'dbv-theme__cards');
      grid.setAttribute('role', 'radiogroup');
      grid.setAttribute('aria-label', t('curatedHeading'));
      Themes.ALL_THEME_IDS.forEach(function (id) {
        var theme = Themes.describe(id);
        var active = id === Themes.getTheme();
        var card = button('dbv-theme__card' + (active ? ' is-active' : ''), undefined, function () { Themes.setTheme(id); });
        card.dataset.themeId = id;
        card.dataset.focusKey = 'card-' + id;
        card.setAttribute('role', 'radio');
        card.setAttribute('aria-checked', String(active));
        card.tabIndex = active ? 0 : -1;
        var sample = el('span', 'dbv-theme__sample');
        sample.style.backgroundColor = theme.tokens['--bg-primary'];
        sample.style.borderColor = theme.tokens['--border'];
        ['--text-primary', '--accent', '--code-keyword', '--code-string'].forEach(function (token) {
          var dot = el('span', 'dbv-theme__dot');
          dot.style.backgroundColor = theme.tokens[token];
          sample.append(dot);
        });
        card.append(sample, el('span', 'dbv-theme__name', name(id)));
        grid.append(card);
      });
      grid.addEventListener('keydown', onCardsKey);
      node.append(grid);
      return node;
    }

    function onCardsKey(event) {
      var ids = Themes.ALL_THEME_IDS;
      var index = ids.indexOf(event.target.dataset.themeId);
      var next = null;
      if (ARROWS[event.key]) next = (index + ARROWS[event.key] + ids.length) % ids.length;
      else if (event.key === 'Home') next = 0;
      else if (event.key === 'End') next = ids.length - 1;
      if (index === -1 || next === null) return;
      event.preventDefault();
      Themes.setTheme(ids[next]);
      focusActiveCard();
    }

    function focusActiveCard() { body.querySelector('[aria-checked="true"]').focus(); }

    function themeSelect(ids, selected, focusKey) {
      var select = el('select', 'dbv-theme__select');
      select.dataset.focusKey = focusKey;
      ids.forEach(function (id) {
        var option = el('option', '', name(id));
        option.value = id;
        option.selected = id === selected;
        select.append(option);
      });
      return select;
    }

    function slots() {
      var node = section('slotsHeading');
      var grid = el('div', 'dbv-theme__slots');
      Themes.getSlots().forEach(function (id, index) {
        var row = el('label', 'dbv-theme__slot');
        var select = themeSelect(Themes.ALL_THEME_IDS, id, 'slot-' + index);
        select.addEventListener('change', function () { Themes.setSlot(index, select.value); });
        row.append(el('span', '', t('slotLabel', { n: index + 1 })), select);
        grid.append(row);
      });
      node.append(grid);
      return node;
    }

    function updateContrast(note) {
      var colors = Themes.getCustom();
      var ratio = Themes.contrastRatio(colors['--text-primary'], colors['--bg-primary']);
      var enough = ratio >= MIN_CONTRAST;
      note.className = 'dbv-theme__contrast ' + (enough ? 'is-ok' : 'is-low');
      // Hacia abajo: 4,46 no debe leerse «4.5» junto a un aviso de que no llega.
      note.textContent = t(enough ? 'contrastOk' : 'contrastLow', { ratio: (Math.floor(ratio * 10) / 10).toFixed(1) });
    }

    function custom() {
      var node = section('customHeading');
      var curated = Themes.CURATED_THEMES.map(function (theme) { return theme.id; });
      var base = themeSelect(curated, Themes.getTheme(), 'clone-from');
      var clone = el('div', 'dbv-theme__clone');
      var apply = button('dbv-theme__btn', t('applyClone'), function () { Themes.copyToCustom(base.value); });
      apply.dataset.focusKey = 'clone-apply';
      base.setAttribute('aria-label', t('cloneFrom'));
      clone.append(el('span', '', t('cloneFrom')), base, apply);

      var note = el('p');
      note.setAttribute('role', 'status');
      updateContrast(note);

      var grid = el('div', 'dbv-theme__colors');
      var colors = Themes.getCustom();
      Themes.CUSTOM_THEME_KEYS.forEach(function (token) {
        var row = el('label', 'dbv-theme__color');
        var input = el('input');
        input.type = 'color';
        input.value = colors[token];
        input.dataset.token = token;
        input.dataset.focusKey = 'color' + token;
        input.addEventListener('input', function () {
          var patch = {};
          patch[token] = input.value;
          picking = true;
          Themes.setCustom(patch);
          picking = false;
          updateContrast(note);
        });
        input.addEventListener('change', render);
        row.append(el('span', '', t('var.' + token.slice(2))), input);
        grid.append(row);
      });
      node.append(clone, note, grid);
      return node;
    }

    // ─── Ventana ─────────────────────────────────────────────────────────────
    function build() {
      overlay = el('div', 'dbv-theme dbv-theme--hidden');
      var card = el('div', 'dbv-theme__dialog');
      card.setAttribute('role', 'dialog');
      card.setAttribute('aria-modal', 'true');
      card.setAttribute('aria-labelledby', 'dbv-theme-title');
      title = el('h2', 'dbv-theme__title');
      title.id = 'dbv-theme-title';
      closeButton = button('dbv-theme__close', '✕', close);
      body = el('div', 'dbv-theme__body');
      var header = el('div', 'dbv-theme__header');
      header.append(title, closeButton);
      card.append(header, body);
      overlay.append(card);
      overlay.addEventListener('mousedown', function (event) { if (event.target === overlay) close(); });
      document.body.append(overlay);
    }

    /** Escape cierra y el tabulador no sale del diálogo. En captura, para que la app no atienda además la tecla. */
    function onKey(event) {
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        close();
      } else if (event.key === 'Tab') {
        var items = Array.from(overlay.querySelectorAll('button, select, input')).filter(function (node) { return node.tabIndex >= 0; });
        var edge = event.shiftKey ? items[0] : items[items.length - 1];
        if (document.activeElement === edge || !overlay.contains(document.activeElement)) {
          event.preventDefault();
          (event.shiftKey ? items[items.length - 1] : items[0]).focus();
        }
      }
    }

    function isOpen() { return overlay !== null && !overlay.classList.contains('dbv-theme--hidden'); }

    function renderDialog() {
      title.textContent = t('dialogTitle');
      closeButton.title = t('close');
      closeButton.setAttribute('aria-label', t('close'));
      var scroll = body.scrollTop;
      keepFocus(body, function () { body.replaceChildren(cards(), slots(), custom()); });
      body.scrollTop = scroll;
    }

    function render() {
      renderQuick();
      if (isOpen() && !picking) renderDialog();
    }

    function open() {
      if (isOpen()) return;
      if (!overlay) build();
      returnFocus = document.activeElement;
      overlay.classList.remove('dbv-theme--hidden');
      renderDialog();
      body.scrollTop = 0;
      focusActiveCard();
      document.addEventListener('keydown', onKey, true);
      if (options.onOpen) options.onOpen();
    }

    function close() {
      if (!isOpen()) return;
      overlay.classList.add('dbv-theme--hidden');
      document.removeEventListener('keydown', onKey, true);
      if (returnFocus && returnFocus.focus) returnFocus.focus();
      if (options.onClose) options.onClose();
    }

    Themes.onChange(render);
    document.addEventListener('dbv-lang-changed', render);
    renderQuick();
    return { open: open, close: close, isOpen: isOpen, render: render };
  }

  root.DBVThemeDialog = { create: create };
})(globalThis);
