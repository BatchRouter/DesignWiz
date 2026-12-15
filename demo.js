const palettePicker = document.querySelector('#palettes');
const activeProduct = document.querySelector('#active-product');
const productRadios = [...palettePicker.querySelectorAll('input[name="palette"]')];
const settingsPalette = document.querySelector('#settings-palette');
for (const radio of productRadios) {
  settingsPalette.add(new Option(radio.labels[0].textContent.trim(), radio.value));
}

function showPalette(key) {
  const product = productRadios.find((radio) => radio.value === (key || 'corewiz'));
  if (!product) return;
  product.checked = true;
  document.querySelector('[data-palette-preview], html.wiz-chrome').dataset.wizProduct = product.value;
  activeProduct.textContent = product.labels[0].textContent.trim();
  settingsPalette.value = key;
}

palettePicker.addEventListener('change', (event) => {
  if (event.target.name === 'palette') showPalette(event.target.value);
});
settingsPalette.addEventListener('change', () => showPalette(settingsPalette.value));

const allFolders = document.querySelector('#all-folders');
const folders = [...document.querySelectorAll('.subfolder')];
function updateSelection() {
  const selected = folders.filter((item) => item.checked).length;
  allFolders.checked = selected === folders.length;
  allFolders.indeterminate = selected > 0 && selected < folders.length;
}
folders.forEach((item) => item.addEventListener('change', updateSelection));
allFolders.addEventListener('change', () => {
  folders.forEach((item) => { item.checked = allFolders.checked; });
  updateSelection();
});
updateSelection();

const form = document.querySelector('#sample-form');
const formStatus = document.querySelector('#form-status');
form.addEventListener('submit', (event) => {
  event.preventDefault();
  formStatus.textContent = 'Settings applied to this preview.';
});
form.addEventListener('reset', () => {
  formStatus.textContent = '';
});

const settings = document.querySelector('#settings');
const settingsSearch = document.querySelector('#settings-search');
const settingsNav = document.querySelector('#settings-pages');
const settingsEmpty = document.querySelector('#settings-empty');
const settingsResults = document.querySelector('#settings-results');
const settingsPages = [...settingsNav.querySelectorAll('button')].map((button) => {
  const pane = document.getElementById(button.getAttribute('aria-controls'));
  return { button, pane, terms: `${button.textContent} ${pane.dataset.settingsKeywords}`.toLowerCase() };
});
let selectedPage = settingsPages[0];
let visiblePages = settingsPages;

function updateSettings() {
  const words = settingsSearch.value.trim().toLowerCase().split(/\s+/).filter(Boolean);
  visiblePages = settingsPages.filter((page) => words.every((word) => page.terms.includes(word)));
  if (visiblePages.length && !visiblePages.includes(selectedPage)) selectedPage = visiblePages[0];
  for (const page of settingsPages) {
    page.button.hidden = !visiblePages.includes(page);
    const current = page === selectedPage && !page.button.hidden;
    if (current) page.button.setAttribute('aria-current', 'true');
    else page.button.removeAttribute('aria-current');
    page.pane.hidden = !current;
  }
  settingsEmpty.hidden = visiblePages.length !== 0;
  settingsResults.textContent = words.length
    ? `${visiblePages.length} matching ${visiblePages.length === 1 ? 'page' : 'pages'}`
    : '';
}

settingsSearch.addEventListener('input', updateSettings);
settingsNav.addEventListener('click', (event) => {
  const page = visiblePages.find(({ button }) => button === event.target.closest('button'));
  if (!page) return;
  selectedPage = page;
  updateSettings();
});
function clearSettingsSearch() {
  settingsSearch.value = '';
  updateSettings();
  settingsSearch.focus();
}
document.querySelector('#settings-clear').addEventListener('click', clearSettingsSearch);

if (/Mac/i.test(navigator.userAgentData?.platform || navigator.platform)) {
  document.querySelector('#settings-find-key').textContent = '⌘';
  document.querySelector('#settings-find-label').textContent = '⌘F';
}

settings.addEventListener('keydown', (event) => {
  if ((event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === 'f') {
    event.preventDefault();
    settingsSearch.focus();
    settingsSearch.select();
    return;
  }
  if (event.target === settingsSearch && event.key === 'Escape' && settingsSearch.value) {
    event.preventDefault();
    clearSettingsSearch();
    return;
  }
  if (event.target !== settingsSearch && !settingsNav.contains(event.target)) return;
  if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
  if (!visiblePages.length || (event.key !== 'ArrowUp' && event.key !== 'ArrowDown')) return;
  event.preventDefault();
  const focused = visiblePages.find((page) => page.button === event.target);
  const current = visiblePages.indexOf(focused || selectedPage);
  const target = current + (event.key === 'ArrowDown' ? 1 : -1);
  selectedPage = visiblePages[Math.max(0, Math.min(target, visiblePages.length - 1))];
  updateSettings();
  if (event.target !== settingsSearch) selectedPage.button.focus();
});

const titlebar = document.querySelector('#titlebar .wiz-titlebar');
const titlebarStatus = document.querySelector('#titlebar .titlebar-status');
const maximizeButton = titlebar.querySelector('[data-window-action="maximize"]');
const [maximizeIcon, restoreIcon] = maximizeButton.querySelectorAll('svg');
const dragArea = titlebar.querySelector('.wiz-titlebar-drag');
let openTitlebarMenu = null;
let maximized = false;
let dragStart = null;

function showTitlebarMenu(button, expanded) {
  const panel = document.getElementById(button.getAttribute('aria-controls'));
  panel.hidden = !expanded;
  button.setAttribute('aria-expanded', String(expanded));
  openTitlebarMenu = expanded ? button : null;
}

function togglePreviewMaximized() {
  maximized = !maximized;
  const action = maximized ? 'Restore' : 'Maximize';
  maximizeButton.setAttribute('aria-label', action);
  maximizeButton.title = action;
  maximizeIcon.toggleAttribute('hidden', maximized);
  restoreIcon.toggleAttribute('hidden', !maximized);
  titlebarStatus.textContent = maximized ? 'Preview window maximized.' : 'Preview window restored.';
}

titlebar.addEventListener('click', (event) => {
  const button = event.target.closest('button');
  if (!button) return;
  if (button.hasAttribute('aria-expanded')) {
    const expanded = button !== openTitlebarMenu;
    if (openTitlebarMenu) showTitlebarMenu(openTitlebarMenu, false);
    if (expanded) showTitlebarMenu(button, true);
    return;
  }
  if (button.closest('.titlebar-menu-panel')) {
    const trigger = openTitlebarMenu;
    trigger.focus();
    showTitlebarMenu(trigger, false);
    titlebarStatus.textContent = `${button.textContent} selected in the preview.`;
    return;
  }
  switch (button.dataset.windowAction) {
    case 'settings':
      settingsSearch.focus();
      break;
    case 'maximize':
      togglePreviewMaximized();
      break;
    case 'minimize':
      titlebarStatus.textContent = 'Minimize requested in the preview.';
      break;
    case 'close':
      titlebarStatus.textContent = 'Close requested in the preview.';
      break;
  }
});

function dismissTitlebarMenu(event) {
  if (openTitlebarMenu && !openTitlebarMenu.parentElement.contains(event.target)) {
    showTitlebarMenu(openTitlebarMenu, false);
  }
}
document.addEventListener('click', dismissTitlebarMenu);
document.addEventListener('focusin', dismissTitlebarMenu);
titlebar.addEventListener('keydown', (event) => {
  if (event.key === 'Escape' && openTitlebarMenu) {
    event.preventDefault();
    const trigger = openTitlebarMenu;
    trigger.focus();
    showTitlebarMenu(trigger, false);
  }
  if ((event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key === ',') {
    event.preventDefault();
    settingsSearch.focus();
  }
});

dragArea.addEventListener('pointerdown', (event) => {
  if (!event.isPrimary || event.button !== 0) return;
  dragStart = { x: event.clientX, y: event.clientY };
  dragArea.setPointerCapture(event.pointerId);
});
dragArea.addEventListener('pointerup', (event) => {
  if (!event.isPrimary || !dragStart) return;
  if (Math.hypot(event.clientX - dragStart.x, event.clientY - dragStart.y) >= 4) {
    titlebarStatus.textContent = 'Window drag requested in the preview.';
  }
  dragStart = null;
});
dragArea.addEventListener('pointercancel', () => { dragStart = null; });
dragArea.addEventListener('dblclick', togglePreviewMaximized);
