// The grimoire page. It decides nothing mechanical: what it draws comes from
// GET /api/state (the engine's view, pending decisions and log), and every
// act it sends is checked by the engine.
'use strict';

const S = {
  state: null,      // the last GET /api/state
  strings: null,    // the catalogue, strings.yaml
  lang: localStorage.getItem('grimoire.lang') || 'en',
  layout: localStorage.getItem('grimoire.layout') || 'circle', // circle or ellipse
  panel: null,      // the open side tab: 'log-panel', 'menu-panel' or null
  cardHidden: false, // the decision card folded to its title
  chars: {},        // character id -> { en, zh, team, ... }
  form: null,       // the answer being built: { decision, alt, values, field }
  filter: { channel: 'all', recipient: '' },
  error: null,      // a page-level error: { key, detail }
};

const $ = (sel, root = document) => root.querySelector(sel);
const el = (tag, attrs = {}, ...children) => {
  const node = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith('on')) node.addEventListener(k.slice(2), v);
    else if (k === 'class') node.className = v;
    else if (k === 'html') node.innerHTML = v;
    else node.setAttribute(k, v === true ? '' : v);
  }
  for (const child of children.flat()) {
    if (child === null || child === undefined || child === false) continue;
    node.append(child instanceof Node ? child : document.createTextNode(String(child)));
  }
  return node;
};

// ---- The catalogue ------------------------------------------------------

function entry(path) {
  return path.split('.').reduce((node, key) => (node == null ? undefined : node[key]), S.strings);
}

/** The text at `path` in the current language, with {placeholders} filled from `vars`. */
function t(path, vars) {
  const e = entry(path);
  if (!e || typeof e[S.lang] !== 'string') return vars ? `${path} ${JSON.stringify(vars)}` : path;
  return fill(e[S.lang], vars || {});
}

function fill(text, vars) {
  return text.replace(/\{([\w.]+)\}/g, (_, name) => {
    const field = name.split('.').pop();
    const value = name.split('.').reduce((v, k) => (v == null ? undefined : v[k]), vars);
    return show(value, field);
  });
}

/** One value of an engine word, in words: a player, a character, a list, a named value. */
function show(value, field) {
  if (value === undefined || value === null) return '—';
  if (Array.isArray(value)) return value.map(v => show(v, field)).join(S.lang === 'zh' ? '、' : ', ');
  if (typeof value === 'boolean') {
    const e = entry(`values.${field}.${value}`) || entry(`values.${value}`);
    return e ? e[S.lang] : String(value);
  }
  if (typeof value === 'number') return String(value);
  if (typeof value === 'string') {
    if (playerById(value)) return playerLabel(value);
    if (S.chars[value]) return charName(value);
    const e = entry(`values.${value}`);
    return e && e[S.lang] ? e[S.lang] : value;
  }
  return JSON.stringify(value);
}

function playerById(id) {
  return (S.state && S.state.players || []).find(p => p.id === id);
}

function playerLabel(id) {
  const p = playerById(id);
  if (!p) return id;
  const name = S.state.names && S.state.names[id];
  return name ? t('ui.player_named', { name, seat: p.seat }) : t('ui.player', { seat: p.seat });
}

function charName(id) {
  const c = S.chars[id];
  return c ? c[S.lang] : id;
}

function icon(id) {
  return el('img', { src: `/icons/${id}.webp`, alt: '', onerror: e => { e.target.style.visibility = 'hidden'; } });
}

// ---- Talking to the grimoire -------------------------------------------

async function api(path, body) {
  try {
    const response = await fetch(path, body === undefined ? {} : {
      method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body),
    });
    const data = await response.json();
    if (!response.ok) return { failed: data };
    return { data };
  } catch (error) {
    return { failed: { error: 'network', detail: String(error) } };
  }
}

/** Send an act; the reply is the new state, a refusal included. */
async function act(path, body) {
  const { data, failed } = await api(path, body);
  if (failed && failed.error === 'no_game' && S.state && S.state.game) {
    // The grimoire restarted while this page stayed open: reload the game it
    // shows from its file. The act is not sent again; the owner repeats it.
    const reloaded = await api('/api/resume', { file: S.state.game });
    if (reloaded.data) {
      S.state = reloaded.data;
      S.form = null;
      S.error = { error: 'reloaded', detail: '' };
      render();
      return false;
    }
    // The file was refused (it failed to rebuild or audit): its reason is the one that matters.
    S.error = reloaded.failed;
    render();
    return false;
  }
  if (failed) {
    S.error = failed;
  } else {
    S.error = null;
    S.form = null;
    S.state = data;
  }
  render();
  return !failed;
}

async function refresh() {
  const { data, failed } = await api('/api/state');
  if (failed) S.error = failed; else S.state = data;
  for (const c of (S.state && S.state.characters) || []) S.chars[c.id] = c;
  render();
}

// ---- The whole page ------------------------------------------------------

function render() {
  document.documentElement.lang = S.lang === 'zh' ? 'zh' : 'en';
  for (const node of document.querySelectorAll('[data-t]')) node.textContent = t(node.dataset.t);
  // The side tabs run down the edge: Latin text turned on its side, Chinese characters stacked upright
  // (vertical writing measures CJK glyphs unreliably with some fonts, and they then overflow the tab).
  for (const tab of document.querySelectorAll('.rail .tab')) {
    const upright = S.lang === 'zh';
    tab.classList.toggle('upright', upright);
    if (upright) tab.replaceChildren(...[...tab.textContent].map(c => el('span', {}, c)));
  }
  $('#lang').textContent = S.lang === 'zh' ? 'English' : '中文';
  const game = S.state && S.state.game;
  $('#back').disabled = !game;
  const overrideOk = game && S.state.features.override;
  $('#override').disabled = !game;
  $('#override').title = overrideOk ? '' : t('ui.override_unavailable');
  const phase = game && S.state.view && S.state.view.phase;
  $('#script').textContent = game && entry(`scripts.${S.state.ruleset}`) ? t(`scripts.${S.state.ruleset}`) : t('ui.title');
  const night = !!phase && phase.kind === 'Night';
  document.body.classList.toggle('night', night);
  document.body.classList.toggle('day', !!phase && phase.kind === 'Day');
  document.body.dataset.layout = S.layout;
  renderStats();
  renderPanels();
  ensureForm();
  renderBoard();
  renderNow();
  renderLog();
  if (!game && !S.setupShown) openSetup();
}

/** The header card's counts, read from the engine's view: the characters in play by type, alive, who can still vote, votes to execute. */
function renderStats() {
  const counts = $('#counts');
  const bar = $('#stats');
  counts.replaceChildren();
  bar.replaceChildren();
  const view = S.state && S.state.game && S.state.view;
  if (!view) return;
  const players = view.players || [];
  for (const team of ['townsfolk', 'outsider', 'minion', 'demon']) {
    const n = players.filter(p => S.chars[p.character] && S.chars[p.character].team === team).length;
    counts.append(el('span', { class: `team t-${team}`, title: `${t(`teams.${team}`)}: ${n}` }, t(`teams_short.${team}`), el('b', {}, n)));
  }
  const stat = (value, label) => el('span', { class: 'stat' }, el('b', {}, value), label);
  if (view.alive !== undefined) bar.append(stat(`${view.alive}/${players.length}`, t('ui.alive')));
  // A dead player votes while their vote token is unspent; without statuses the view cannot say.
  if (players.length && players.every(p => Array.isArray(p.statuses))) {
    const voters = players.filter(p => p.life !== 'Dead' || !p.statuses.some(s => s.kind === 'DeadVoteUsed')).length;
    bar.append(stat(voters, t('ui.can_vote')));
  }
  if (view.votes_needed !== undefined) bar.append(stat(view.votes_needed, t('ui.votes_needed')));
}

/** The side tabs: one drawer open at a time; the menu holds the tools and the layout choice. */
function renderPanels() {
  for (const tab of document.querySelectorAll('.rail .tab')) {
    const id = tab.getAttribute('aria-controls');
    tab.setAttribute('aria-expanded', String(S.panel === id));
    $(`#${id}`).hidden = S.panel !== id;
  }
  const layouts = $('#layouts');
  layouts.replaceChildren();
  for (const layout of ['circle', 'ellipse']) {
    layouts.append(el('button', {
      role: 'radio', 'aria-checked': String(S.layout === layout), 'aria-pressed': String(S.layout === layout),
      onclick: () => { S.layout = layout; localStorage.setItem('grimoire.layout', layout); render(); },
    }, t(`ui.layout_${layout}`)));
  }
}

function phaseText(phase) {
  return t(`phases.${phase.kind}`, phase);
}

// ---- Setup and saved games ----------------------------------------------

async function openSetup() {
  const dialog = $('#setup');
  S.setupShown = true;
  dialog.onclose = () => { S.setupShown = false; };
  // Without a game there is nothing behind the sheet to go back to.
  dialog.oncancel = e => { if (!S.state.game) e.preventDefault(); };
  const { data: games = [] } = await api('/api/games');
  const chars = S.state.characters;
  let count = Number(dialog.dataset.count || 5);
  const chosen = {};
  const drunk = {};

  const draw = (diagnostics) => {
    dialog.replaceChildren();
    dialog.append(el('h2', {}, t('ui.setup_title')));
    if (S.state.game) {
      dialog.append(el('div', { class: 'row' }, el('button', { onclick: () => dialog.close() }, t('ui.back_to_game'))));
    }
    // Resume: the newest unfinished game first.
    const unfinished = games.filter(g => g.status !== 'TERMINAL');
    dialog.append(el('h3', {}, t('ui.resume')));
    if (!S.state.features.resume) dialog.append(el('p', { class: 'quiet' }, t('ui.resume_unavailable')));
    if (!games.length) dialog.append(el('p', { class: 'quiet' }, t('ui.no_saved_games')));
    const list = el('ul', { class: 'list' });
    for (const g of games.slice(0, 12)) {
      const status = g.status ? t(`ui.status_${g.status}`) : '';
      list.append(el('li', {}, el('button', {
        class: g === unfinished[0] ? 'primary' : '',
        disabled: !S.state.features.resume,
        onclick: () => resume(g.file),
      }, `${g.file.replace('.json', '')} · ${t('ui.n_players', { n: g.players })} · ${status}`)));
    }
    dialog.append(list);

    // A new game: the owner gives each seat the character drawn for it.
    dialog.append(el('h3', {}, t('ui.new_game')));
    const counter = el('select', { onchange: e => { count = Number(e.target.value); dialog.dataset.count = count; draw(); } });
    for (let n = 5; n <= 15; n++) counter.append(el('option', { value: n, selected: n === count }, t('ui.n_players', { n })));
    dialog.append(el('div', { class: 'row' }, counter));
    const seats = el('div', { class: 'seats-setup' });
    for (let n = 1; n <= count; n++) {
      const id = `p${n}`;
      // Redrawn only when the Drunk comes or goes, which adds or removes its belief picker.
      const pick = el('select', {
        'aria-label': t('ui.player', { seat: n }),
        onchange: e => {
          const was = chosen[id];
          chosen[id] = e.target.value;
          if (was === 'drunk' || chosen[id] === 'drunk') draw();
        },
      }, el('option', { value: '' }, '—'));
      for (const team of ['townsfolk', 'outsider', 'minion', 'demon']) {
        const group = el('optgroup', { label: t(`teams.${team}`) });
        for (const c of chars.filter(c => c.team === team)) group.append(el('option', { value: c.id, selected: chosen[id] === c.id }, c[S.lang]));
        pick.append(group);
      }
      const label = el('label', {}, el('b', {}, n), pick);
      if (chosen[id] === 'drunk') {
        const thinks = el('select', { 'aria-label': t('ui.drunk_thinks'), onchange: e => { drunk[id] = e.target.value; } }, el('option', { value: '' }, t('ui.drunk_thinks')));
        for (const c of chars.filter(c => c.team === 'townsfolk')) thinks.append(el('option', { value: c.id, selected: drunk[id] === c.id }, c[S.lang]));
        label.append(thinks);
      }
      seats.append(label);
    }
    dialog.append(seats);
    if (diagnostics) for (const d of diagnostics) dialog.append(el('p', { class: 'diag' }, diagnosticText(d)));
    dialog.append(el('div', { class: 'actions' }, el('button', {
      class: 'primary',
      onclick: async () => {
        const characters = {};
        for (let n = 1; n <= count; n++) if (chosen[`p${n}`]) characters[`p${n}`] = chosen[`p${n}`];
        const drunks = Object.entries(drunk)
          .filter(([p, c]) => c && chosen[p] === 'drunk')
          .map(([player, townsfolk]) => ({ player, townsfolk }));
        const { data, failed } = await api('/api/new', { players: count, characters, drunk: drunks });
        if (failed) return draw(failed.diagnostics || [{ code: failed.error, message: failed.detail }]);
        S.state = data; S.form = null; S.error = null;
        dialog.close();
        render();
      },
    }, t('ui.start'))));
  };
  draw();
  if (!dialog.open) dialog.showModal();
}

async function resume(file) {
  const { data, failed } = await api('/api/resume', { file });
  if (failed) {
    S.error = failed;
    $('#setup').close();
    render();
    return;
  }
  S.state = data; S.form = null; S.error = null;
  $('#setup').close();
  render();
}

function diagnosticText(d) {
  const code = d.code && entry(`diagnostics.${d.code}`) ? t(`diagnostics.${d.code}`) : (d.code ? t(`errors.${d.code}`) : '');
  return [code, oneLanguage(d.message)].filter(Boolean).join(S.lang === 'zh' ? '：' : ': ');
}

/**
 * The engine writes the reason it stopped in both languages, "English. / 中文。";
 * the page shows the half in the current language. A message not in that form
 * is shown whole.
 */
function oneLanguage(message) {
  if (typeof message !== 'string') return message;
  const halves = message.split(' / ');
  if (halves.length !== 2 || !/[\u3400-\u9fff]/.test(halves[1]) || /[\u3400-\u9fff]/.test(halves[0])) return message;
  return halves[S.lang === 'zh' ? 1 : 0].trim();
}

// ---- Start ---------------------------------------------------------------

async function start() {
  const { data, failed } = await api('/api/strings');
  if (failed) { document.body.textContent = `strings.yaml: ${failed.detail}`; return; }
  S.strings = data;
  $('#lang').addEventListener('click', () => {
    S.lang = S.lang === 'zh' ? 'en' : 'zh';
    localStorage.setItem('grimoire.lang', S.lang);
    render();
  });
  $('#games').addEventListener('click', openSetup);
  for (const tab of document.querySelectorAll('.rail .tab')) {
    tab.addEventListener('click', () => {
      const id = tab.getAttribute('aria-controls');
      S.panel = S.panel === id ? null : id;
      renderPanels();
    });
  }
  document.addEventListener('keydown', e => { if (e.key === 'Escape' && S.panel && !document.querySelector('dialog[open]')) { S.panel = null; renderPanels(); } });
  $('#back').addEventListener('click', openBack);
  $('#override').addEventListener('click', openOverride);
  window.addEventListener('resize', () => renderBoard());
  await refresh();
  // The painting changes slowly between night and day, but not on the first draw.
  requestAnimationFrame(() => document.body.classList.add('settled'));
}
