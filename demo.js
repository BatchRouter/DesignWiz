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

for (const slider of document.querySelectorAll('.wiz-slider')) {
  const update = () => {
    const [min, max] = [Number(slider.min || 0), Number(slider.max || 100)];
    slider.style.setProperty('--wiz-slider-part', (slider.valueAsNumber - min) / (max - min));
  };
  slider.addEventListener('input', update);
  // A browser may restore the value of the last visit.
  addEventListener('pageshow', update);
}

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

const sunsetLibrary = document.querySelector('#sunset-library');

function initializeSunsetLibrary() {
  if (!sunsetLibrary.open) return;
  sunsetLibrary.removeEventListener('toggle', initializeSunsetLibrary);

  const status = document.querySelector('#sunset-status');
  if (!globalThis.wizIcons?.length) {
    status.textContent = 'The Wiz Sunset icon catalog could not be loaded.';
    return;
  }

  const search = document.querySelector('#sunset-search');
  const group = document.querySelector('#sunset-group');
  const theme = document.querySelector('#sunset-theme');
  const grid = document.querySelector('#sunset-grid');
  const icons = globalThis.wizIcons.map(({ id, group }) => ({
    id,
    group,
    name: id.replaceAll('-', ' ').replace(/\b[a-z]/g, letter => letter.toUpperCase()).replace(/wiz$/, 'Wiz'),
  }));

  function showIcons() {
    const words = search.value.trim().toLowerCase().split(/[\s-]+/).filter(Boolean);
    const matches = icons.filter(icon => (!group.value || group.value === icon.group) && words.every(word => icon.id.includes(word)));
    grid.replaceChildren(...matches.map(({ id, name }) => {
      const item = document.createElement('li');
      const link = document.createElement('a');
      link.href = `icons/svg/${id}.svg`;
      link.download = `${id}.svg`;
      link.setAttribute('aria-label', `Download ${name} SVG`);

      const preview = document.createElement('span');
      preview.className = 'sunset-preview';
      const image = new Image(48, 48);
      image.alt = '';
      image.loading = 'lazy';
      image.src = link.href;
      preview.append(image);

      const label = document.createElement('span');
      label.className = 'sunset-icon-name';
      label.textContent = name;
      link.append(preview, label);
      item.append(link);
      return item;
    }));

    status.textContent = matches.length
      ? `${matches.length} ${matches.length === 1 ? 'icon' : 'icons'}`
      : 'No icons match your filters.';
  }

  function showBackground() {
    grid.dataset.theme = theme.value;
  }

  document.querySelector('#sunset-controls').hidden = false;
  search.addEventListener('input', showIcons);
  group.addEventListener('change', showIcons);
  theme.addEventListener('change', showBackground);
  showBackground();
  showIcons();
}

sunsetLibrary.addEventListener('toggle', initializeSunsetLibrary);
initializeSunsetLibrary();
