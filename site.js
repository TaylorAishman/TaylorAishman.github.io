// Keyboard layer. The page reads and navigates fully without it.
const $ = (s) => document.querySelector(s);
const root = document.documentElement;
const body = document.body;
const guide = $('#guide'), palette = $('#palette'), input = $('#palette input');
const results = $('#results'), cartridge = $('#cartridge'), echo = $('#echo');
root.classList.add('has-js');

function setCartridge(name) {
  root.dataset.theme = name;
  cartridge.value = name;
  try { localStorage.setItem('cartridge', name); } catch {}
}
function nextCartridge() {
  setCartridge(cartridge.options[(cartridge.selectedIndex + 1) % cartridge.options.length].value);
}
function toggleReading() {
  if (body.dataset.reading) delete body.dataset.reading; else body.dataset.reading = 'mono';
}

// One vocabulary: the guide and the palette both read this list, in this order.
const go = (id) => () => { location.hash = id; document.getElementById(id).scrollIntoView(); };
const commands = [
  { key: 'h', name: 'home', run: go('home') },
  { key: 'p', name: 'projects', run: go('projects') },
  { key: 'r', name: 'resume', run: go('resume') },
  { key: 'g', name: 'open github', run: () => { location.href = 'https://github.com/TaylorAishman'; } },
  { key: 'l', name: 'open linkedin', run: () => { location.href = 'https://www.linkedin.com/in/tayloraishman/'; } },
  { key: 't', name: 'next theme', run: nextCartridge },
  { key: 'm', name: 'mono reading', run: toggleReading },
  { key: 'c', name: 'commands', run: openPalette },
];

setCartridge([...cartridge.options].some((o) => o.value === root.dataset.theme) ? root.dataset.theme : 'ochre');
cartridge.addEventListener('change', () => setCartridge(cartridge.value));

// After a pointer action, name its key for four seconds.
let echoTimer;
function say(text) {
  echo.textContent = text;
  clearTimeout(echoTimer);
  echoTimer = setTimeout(() => { echo.textContent = ''; }, 4000);
}
document.querySelectorAll('.ph-tab').forEach((tab, i) => tab.addEventListener('click', (e) => {
  if (e.detail) say(`${tab.hash.slice(1)} · next time ${i + 1}`);
}));

// Guide: space, then a key. It appears only after a pause.
let leader = false, guideTimer;
function setMode(mode, word) {
  body.dataset.mode = mode;
  $('#mode').textContent = word;
}
function closeGuide() {
  leader = false;
  clearTimeout(guideTimer);
  guide.hidden = true;
  setMode('normal', 'BROWSE');
}
function startGuide(delay) {
  leader = true;
  guideTimer = setTimeout(() => { guide.hidden = false; setMode('command', 'COMMAND'); }, delay);
}
for (const c of commands) {
  const b = document.createElement('button');
  b.type = 'button';
  b.className = 'ph-guide__item';
  b.innerHTML = `<kbd class="ph-key">${c.key}</kbd>${c.name}`;
  b.addEventListener('click', (e) => { closeGuide(); c.run(); if (e.detail) say(`${c.name} · next time space ${c.key}`); });
  guide.querySelector('.ph-guide__grid').append(b);
}
$('#guide-btn').addEventListener('click', () => (leader ? closeGuide() : startGuide(0)));
document.addEventListener('pointerdown', (e) => {
  if (leader && !guide.contains(e.target) && !e.target.closest('#guide-btn')) closeGuide();
});

// Palette: fixed order, filtered by substring, so the same query gives the same result.
let shown = [], at = 0;
function draw() {
  const q = input.value.trim().toLowerCase();
  shown = commands.filter((c) => c.run !== openPalette && c.name.includes(q));
  at = Math.max(0, Math.min(at, shown.length - 1));
  results.replaceChildren(...shown.map((c, i) => {
    const li = document.createElement('li');
    li.className = 'ph-menu__item';
    li.id = `cmd-${i}`;
    li.setAttribute('role', 'option');
    li.setAttribute('aria-selected', i === at);
    const from = c.name.indexOf(q), to = from + q.length;
    li.innerHTML = `${c.name.slice(0, from)}<mark>${c.name.slice(from, to)}</mark>${c.name.slice(to)}`
      + `<span class="ph-menu__meta"><span class="ph-keys"><kbd class="ph-key">space</kbd><kbd class="ph-key">${c.key}</kbd></span></span>`;
    li.addEventListener('click', () => pick(i));
    return li;
  }));
  if (!shown.length) {
    const li = document.createElement('li');
    li.className = 'ph-menu__item';
    li.setAttribute('aria-disabled', 'true');
    li.textContent = 'No such command. Yet.';
    results.append(li);
  }
  if (shown.length) input.setAttribute('aria-activedescendant', `cmd-${at}`);
  else input.removeAttribute('aria-activedescendant');
}
function openPalette() {
  closeGuide();
  if (palette.open) return;
  input.value = '';
  at = 0;
  draw();
  palette.showModal();
  input.focus();
}
function pick(i) {
  const c = shown[i];
  if (!c) return;
  palette.close();
  c.run();
}
$('#palette-btn').addEventListener('click', openPalette);
input.addEventListener('input', () => { at = 0; draw(); });
palette.addEventListener('click', (e) => { if (e.target === palette) palette.close(); });
palette.addEventListener('keydown', (e) => {
  if (e.key === 'ArrowDown') at += 1;
  else if (e.key === 'ArrowUp') at -= 1;
  else if (e.key === 'Enter') { e.preventDefault(); pick(at); return; }
  else return;
  e.preventDefault();
  draw();
});

document.addEventListener('keydown', (e) => {
  if (palette.open) return;
  if (e.ctrlKey && e.key === 'k') { e.preventDefault(); openPalette(); return; }
  if (e.ctrlKey || e.metaKey || e.altKey) return;
  if (leader) {
    if (e.key === 'Escape') { closeGuide(); return; }
    const c = commands.find((x) => x.key === e.key);
    if (c) { e.preventDefault(); closeGuide(); c.run(); }
    else if (e.key === ' ' && !guide.contains(e.target)) { e.preventDefault(); closeGuide(); }
    return;
  }
  if (e.target.closest('input, select, button')) return;
  if (e.key === ' ' && !e.shiftKey) { e.preventDefault(); startGuide(400); }
  else if (e.key === ':') { e.preventDefault(); openPalette(); }
  else if (['1', '2', '3'].includes(e.key)) commands[e.key - 1].run();
});

// Where am I: the last section whose top has passed the upper third of the window.
const sections = [...document.querySelectorAll('main > section')];
function locate() {
  const end = innerHeight + scrollY >= root.scrollHeight - 2;
  const current = end ? sections.at(-1) : sections.filter((s) => s.getBoundingClientRect().top < innerHeight / 3).at(-1) || sections[0];
  $('#where').textContent = current.id;
  document.querySelectorAll('.ph-tab').forEach((t) => {
    if (t.hash === `#${current.id}`) t.setAttribute('aria-current', 'true'); else t.removeAttribute('aria-current');
  });
}
addEventListener('scroll', locate, { passive: true });
addEventListener('resize', locate);
locate();

// One project pane is active: the last one pointed at or focused.
document.querySelectorAll('.grid .ph-pane').forEach((pane) => {
  const activate = () => { $('.grid .is-active').classList.remove('is-active'); pane.classList.add('is-active'); };
  pane.addEventListener('pointerenter', activate);
  pane.addEventListener('focusin', activate);
});
