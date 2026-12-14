// The town square: one token per seat, clockwise from the top, and around
// each token its reminder tokens, as on a physical grimoire: the engine's
// statuses with the character that caused them, what each player was told
// (placed where the Storyteller would place it), the phase's choices, and the
// owner's notes.
'use strict';

/**
 * Choices the engine committed this phase, drawn on their targets: [actor field, target field, reminder,
 * and the status the choice causes, whose reminder already says it]. Only that status hides the choice:
 * a Fortune Teller's Red Herring does not hide their nomination of the same player.
 */
const CHOICES = {
  PoisonerChose: ['poisoner', 'target', 'Chosen', 'Poisoned'],
  MonkChose: ['monk', 'target', 'Chosen', 'Protected'],
  ImpAttacked: ['imp', 'target', 'Attacked'],
  FortuneTellerChose: ['fortune_teller', 'players', 'Chosen'],
  SlayerChose: ['slayer', 'target', 'Shot'],
  SlayerClaimWithoutAbility: ['player', 'target', 'Shot'],
  Nominated: ['nominator', 'nominee', 'Nominee'],
  RavenkeeperChose: ['ravenkeeper', 'target', 'Chosen'],
  ButlerChose: ['butler', 'target', 'Chosen', 'Master'],
};

function viewOf(id) {
  return ((S.state.view && S.state.view.players) || []).find(p => p.player === id);
}

/**
 * Every player's reminder tokens: { icon, caption, value, title, kind } by player id.
 * kind: status (the actual state), told (information given), choice, note.
 */
function reminders() {
  const out = new Map(S.state.players.map(p => [p.id, []]));
  const add = (player, r) => { if (out.has(player)) out.get(player).push(r); };
  const causes = new Set(); // "kind:actor>target" already shown by a status, so the choice causing it is not repeated
  for (const view of S.state.view.players || []) {
    if (Array.isArray(view.statuses)) {
      for (const s of view.statuses) {
        if (s.kind === 'DeadVoteUsed') continue; // drawn as the missing vote token
        if (s.by) causes.add(`${s.kind}:${s.by}>${view.player}`);
        // A status set by override has no causing player or character (D93).
        const cause = s.by ? s.by : (s.character ? null : t('statuses.ByOverride'));
        add(view.player, { kind: 'status', icon: s.character, caption: t(`statuses.${s.kind}`),
          title: cause ? t('ui.status_by', { status: t(`statuses.${s.kind}`), by: cause }) : t(`statuses.${s.kind}`) });
      }
    } else if (view.poisoned_by) {
      // Before the view lists statuses, the poisoning it already carries.
      const poisoner = viewOf(view.poisoned_by);
      causes.add(`Poisoned:${view.poisoned_by}>${view.player}`);
      add(view.player, { kind: 'status', icon: poisoner ? poisoner.character : 'poisoner', caption: t('statuses.Poisoned'),
        title: t('ui.status_by', { status: t('statuses.Poisoned'), by: view.poisoned_by }) });
    }
    if (view.thinks) {
      add(view.player, { kind: 'status', icon: view.thinks, caption: t('reminders.Thinks'),
        title: t('statuses.Thinks', { character: view.thinks }) });
    }
  }
  // Information given, kept from the night it was given until the next dusk.
  const phase = S.state.view.phase;
  for (const told of S.state.view.told || []) {
    if (!phase || told.phase.number !== phase.number) continue;
    const ev = told.event;
    const title = t(`events.${ev.type}`, ev);
    const e = entry(`events.${ev.type}`);
    const short = e && e.short ? fill(e.short[S.lang], ev) : title;
    if (ev.shown && ev.shown.marked) {
      // "One of these two is the X": the X on the marked player, Wrong on the other.
      add(ev.shown.marked, { kind: 'told', icon: told.character, caption: charName(ev.shown.character), title, told });
      add(ev.shown.wrong, { kind: 'told', icon: told.character, caption: t('reminders.Wrong'), title, told });
    } else if (Array.isArray(ev.bluffs)) {
      for (const bluff of ev.bluffs) add(told.recipient, { kind: 'told', icon: bluff, caption: t('reminders.Bluff'), title, told });
    } else if (short.length <= 3) {
      // A number or a yes / no: the value itself, large, on the recipient.
      add(told.recipient, { kind: 'told', icon: told.character, value: short, caption: charName(told.character), title, told });
    } else {
      add(told.recipient, { kind: 'told', icon: told.character, caption: short, title, told });
    }
  }
  for (const e of phaseEvents()) {
    const spec = CHOICES[e.event.type];
    if (!spec) continue;
    const actor = e.event[spec[0]];
    const actorView = viewOf(actor);
    const title = t(`events.${e.event.type}`, e.event);
    for (const target of [].concat(e.event[spec[1]])) {
      if (spec[3] && causes.has(`${spec[3]}:${actor}>${target}`)) continue;
      add(target, { kind: 'choice', icon: actorView && actorView.character, caption: t(`reminders.${spec[2]}`), title });
    }
    if (e.event.type === 'Nominated') add(actor, { kind: 'choice', icon: actorView && actorView.character, caption: t('reminders.Nominator'), title });
  }
  for (const { player, night } of recentDeaths()) {
    // A night's death seen by the day after it is last night's; a day's death seen that night is still today's.
    const nowNight = (S.state.view.phase || {}).kind === 'Night';
    const caption = t(night ? (nowNight ? 'reminders.DiedNight' : 'reminders.DiedLastNight') : 'reminders.DiedDay');
    add(player, { kind: 'status', glyph: '✝', caption, title: caption });
  }
  for (const note of S.state.notes || []) {
    add(note.player, { kind: 'note', icon: note.icon, caption: note.label, title: t('ui.note_hint'), note });
  }
  return out;
}

/**
 * Where a seat's reminders go, relative to the token's centre: in rings around the token, nearest the
 * centre of the square first, each spot clear of the token's own marks (the night-order badges at its
 * sides, the seat plaque below, the dead vote), of the other tokens and the reminders already placed on
 * any seat, of the centre's text and the header card, and inside the square. Layout only: it decides
 * where a mark is drawn, never which marks there are.
 */
function reminderSpots(count, inward, size, d, room = {}) {
  const s = size;
  const marks = [
    { x: -0.485 * s, y: 0, r: 0.145 * s + 2 }, // first night's badge
    { x: 0.485 * s, y: 0, r: 0.145 * s + 2 }, // other nights' badge
    { x: 0, y: 0.61 * s + 4, r: 0.13 * s + 4 }, // the seat plaque
    { x: 0.44 * s, y: 0.56 * s, r: 0.12 * s }, // the dead vote
  ];
  const spots = [];
  // The other tokens, and the edges of the square, as `room` gives them relative to this token.
  for (const t of room.tokens || []) marks.push(t);
  const inside = (x, y) => !room.box || (x - d / 2 >= room.box.left && x + d / 2 <= room.box.right
    && y - d / 2 >= room.box.top && y + d / 2 <= room.box.bottom);
  const at = room.at || { x: 0, y: 0 };
  const h = room.header;
  const offHeader = (x, y) => !h || x + at.x + d / 2 < h.left || x + at.x - d / 2 > h.right
    || y + at.y + d / 2 < h.top || y + at.y - d / 2 > h.bottom;
  // Reminders other seats placed already, relative to this token (`room.taken` holds them in the square's frame).
  const taken = room.taken || [];
  const clear = (x, y) => inside(x, y) && offHeader(x, y) && marks.every(m => Math.hypot(x - m.x, y - m.y) >= m.r + d / 2)
    && spots.every(p => Math.hypot(x - p.x, y - p.y) >= d * 1.04)
    && taken.every(p => Math.hypot(x + at.x - p.x, y + at.y - p.y) >= (d + p.d) / 2 + 2);
  for (let ring = 0; spots.length < count && ring < 6; ring++) {
    const radius = s / 2 + d / 2 + 4 + ring * (d + 6);
    const step = (d * 0.55) / radius; // half a disc: a spot may sit between two that are taken
    // Outward from the direction of the centre, alternately to each side, over at most three quarters of a turn.
    const reach = Math.floor((Math.PI * 0.75) / step);
    for (let k = 0; k <= 2 * reach && spots.length < count; k++) {
      const off = k % 2 ? Math.ceil(k / 2) : -k / 2;
      const a = inward + off * step;
      const x = Math.round(radius * Math.cos(a)), y = Math.round(radius * Math.sin(a));
      if (clear(x, y)) spots.push({ x, y });
    }
  }
  // Never drop a reminder: any left over stack outside the last ring.
  while (spots.length < count) {
    const radius = s / 2 + d / 2 + 4 + (6 + spots.length) * (d + 6);
    spots.push({ x: Math.round(radius * Math.cos(inward)), y: Math.round(radius * Math.sin(inward)) });
  }
  for (const p of spots) taken.push({ x: p.x + at.x, y: p.y + at.y, d });
  return spots;
}

/** A player's reminder tokens: dark discs with the cause's icon and a short label, fanned beside the token toward the centre. */
function reminderTokens(player, list, angle, size, room) {
  const d = Math.round(Math.max(26, Math.min(60, size * 0.5)));
  const spots = reminderSpots(list.length, angle + Math.PI, size, d, room);
  const out = [];
  list.forEach((r, i) => {
    const { x, y } = spots[i];
    const attrs = { class: `rem ${r.kind}${r.value ? ' valued' : ''}`, title: r.title, style: `--d:${d}px;transform:translate(${x}px,${y}px)` };
    // A told reminder shows its player again what they learned.
    const screen = r.told && learnedScreen(r.told.event, r.told.recipient);
    if (screen) Object.assign(attrs, { role: 'button', tabindex: '0', onclick: e => { e.stopPropagation(); openShow(screen); } });
    if (r.note) {
      Object.assign(attrs, {
        draggable: 'true',
        ondragstart: e => e.dataTransfer.setData('text/note', r.note.id),
        onclick: e => { e.stopPropagation(); openSeat(player); },
      });
    }
    // The label shrinks to fit the disc; the whole text is in the title.
    // A number speaks for itself beside its icon; other labels may take two lines, sized by their longest word.
    const cap = r.value ? '' : r.caption || '';
    const width = w => [...w].reduce((n, c) => n + (c.charCodeAt(0) > 0x2e80 ? 1 : 0.56), 0);
    const wide = Math.max(1, ...cap.split(' ').map(width));
    const font = Math.max(7, Math.min(d * 0.22, (d * 0.72) / wide));
    out.push(el('span', attrs,
      el('span', { class: 'disc' },
        r.icon ? icon(r.icon) : el('span', { class: 'glyph' }, r.glyph || '✎'),
        r.value ? el('b', { class: 'value' }, r.value) : null,
        cap ? el('span', { class: 'lab', style: `font-size:${font.toFixed(1)}px` }, cap) : null)));
  });
  return out;
}

/** Each player's place in a night order, counted among the characters in play: the engine gives the script's places, the page numbers them densely. */
function nightRanks(players, key) {
  const places = [...new Set(players.map(p => p[key]).filter(n => typeof n === 'number'))].sort((a, b) => a - b);
  return value => (typeof value === 'number' ? places.indexOf(value) + 1 : null);
}

/** At night, whose turn the pending decision is: the player it asks, the one whose ability a registration serves, or the actor its prompt names after their character. */
function awakePlayers() {
  const phase = S.state.view && S.state.view.phase;
  const decision = phase && phase.kind === 'Night' ? selectedDecision() : null;
  if (!decision) return [];
  const prompt = decision.prompt;
  if (prompt.context && prompt.context.ability_of) return [prompt.context.ability_of];
  if (decision.owner && decision.owner.role === 'player') return [decision.owner.player];
  return Object.entries(prompt)
    .filter(([field, value]) => S.chars[field.replace(/_/g, '')] && typeof value === 'string' && playerById(value))
    .map(([, value]) => value);
}

/** The seats' box in the window, and each seat's centre in it, in pixels: a circle, or an ellipse that uses a wide screen. */
function layoutSeats(count) {
  const board = $('#board');
  const W = board.clientWidth, H = board.clientHeight;
  const narrow = W < 700;
  const ellipse = S.layout === 'ellipse' && !narrow;
  // The open decision card keeps the room at the right; folded, the board takes the whole window.
  const reserve = narrow || S.cardHidden ? 0 : 380 + 64;
  // A phone in portrait gets a tall oval that uses its height.
  const full = narrow || ellipse;
  const boxW = narrow ? W : ellipse ? Math.max(H, W - reserve) : Math.min(W, H), boxH = full ? H : Math.min(W, H);
  const angleOf = i => -Math.PI / 2 + (2 * Math.PI * i) / count;
  const at = (rx, ry) => Array.from({ length: count }, (_, i) => ({ x: boxW / 2 + rx * Math.cos(angleOf(i)), y: boxH / 2 + ry * Math.sin(angleOf(i)) }));
  const gap = list => Math.min(...list.map((p, i) => { const q = list[(i + 1) % list.length]; return Math.hypot(p.x - q.x, p.y - q.y); }));
  // The token's size follows the room between neighbours; the radius then leaves room for the token and its plaque.
  const pad = narrow ? 8 : 18;
  let size = Math.min(150, Math.min(boxW, boxH) / 4.2, gap(at(boxW / 2 - pad, boxH / 2 - pad)) * 0.66);
  let points;
  for (let pass = 0; pass < 2; pass++) {
    const rx = boxW / 2 - size / 2 - pad - (ellipse ? 40 : 0), ry = boxH / 2 - size / 2 - pad - (narrow ? 8 : 22);
    points = at(rx, ry);
    size = Math.min(size, gap(points) * (narrow ? 0.72 : 0.8));
  }
  // The seats move left of the open decision card when the window is wide enough, but no further than keeps the header card clear.
  let shift = Math.max(0, Math.min(reserve, W - boxW - (ellipse ? 0 : 24)));
  const head = $('.head').getBoundingClientRect();
  const r = size / 2;
  const hits = left => points.some(p => p.x + left - r < head.right + 6 && p.y + (H - boxH) / 2 - r < head.bottom + 6);
  while (shift > 0 && hits((W - shift - boxW) / 2)) shift -= 8;
  return { boxW, boxH, shift, size: Math.max(34, Math.round(size)), points, angleOf };
}

function renderBoard() {
  const seats = $('#seats');
  const centre = $('#centre');
  const square = $('#square');
  seats.replaceChildren();
  centre.replaceChildren();
  const state = S.state;
  if (!state || !state.game) return;
  const players = [...state.players].sort((a, b) => a.seat - b.seat);
  const { boxW, boxH, shift, size, points, angleOf } = layoutSeats(players.length);
  square.style.marginRight = `${shift}px`;
  square.style.width = `${boxW}px`;
  square.style.height = `${boxH}px`;
  // The header card floats over the square's corner: reminders keep out of it, in the square's frame.
  const sq = square.getBoundingClientRect(), hd = $('.head').getBoundingClientRect();
  const header = { left: hd.left - sq.left - 4, top: hd.top - sq.top - 4, right: hd.right - sq.left + 4, bottom: hd.bottom - sq.top + 4 };
  // Seats are marked as choices only when some are not: marking every seat tells nothing.
  const offered = seatOptions(); // set by the answer being built, or null
  const options = offered && players.some(p => !offered.includes(p.id)) ? offered : null;
  const chosen = chosenSeats();
  const marks = reminders();
  const views = state.view.players || [];
  const firstRank = nightRanks(views, 'first_night');
  const otherRank = nightRanks(views, 'other_nights');
  const phase = state.view.phase || {};
  // A badge is grey when its night order does not apply now: the first night's once it is over, the others' during it.
  const firstOver = phase.kind === 'Day' || (phase.kind === 'Night' && phase.number > 1);
  const firstNow = phase.kind === 'Night' && phase.number === 1;
  const awake = awakePlayers();
  const taken = []; // every seat's reminders, so that one seat's do not cover another's
  players.forEach((player, index) => {
    const view = viewOf(player.id) || {};
    const pos = points[index];
    const classes = ['seat'];
    if (view.alignment) classes.push(view.alignment.toLowerCase());
    const dead = view.life === 'Dead';
    if (dead) classes.push('dead');
    if (options) classes.push(options.includes(player.id) ? 'option' : 'inactive');
    if (chosen.includes(player.id)) classes.push('chosen');
    if (awake.includes(player.id)) classes.push('awake');
    const usedVote = Array.isArray(view.statuses) && view.statuses.some(s => s.kind === 'DeadVoteUsed');
    const showVote = dead && Array.isArray(view.statuses) && !usedVote;
    const block = state.view.block && state.view.block.player === player.id;
    const name = state.names && state.names[player.id];
    const badge = (cls, rank, grey, key) => (rank ? el('span', { class: `badge ${cls}${grey ? ' off' : ''}`, title: t(key, { n: rank }) }, rank) : null);
    const token = el('button', {
      class: 'token',
      'aria-label': `${playerLabel(player.id)} · ${charName(view.character)}${awake.includes(player.id) ? ` · ${t('ui.awake')}` : ''}`,
      title: S.chars[view.character] ? S.chars[view.character][`ability_${S.lang}`] : null,
      onclick: () => (offered ? pickSeat(player.id) : openSeat(player.id)),
    },
      view.character ? icon(view.character) : null,
      view.character ? tokenName(charName(view.character)) : null,
      el('span', { class: 'shroud', title: t('ui.dead') }),
      block ? el('span', { class: 'block-mark' }, t('ui.on_block', { votes: state.view.block.votes })) : null);
    const seat = el('div', {
      class: classes.join(' '), style: `left:${pos.x}px;top:${pos.y}px;--size:${size}px`, 'data-player': player.id,
      ondragover: e => { e.preventDefault(); seat.classList.add('drop'); },
      ondragleave: () => seat.classList.remove('drop'),
      ondrop: e => { e.preventDefault(); seat.classList.remove('drop'); moveNote(e.dataTransfer.getData('text/note'), player.id); },
    },
      el('div', { class: 'rems' }, reminderTokens(player.id, marks.get(player.id) || [], angleOf(index), size, {
        tokens: [
          ...points.filter((_, i) => i !== index).map(q => ({ x: q.x - pos.x, y: q.y - pos.y, r: size / 2 + 2 })),
          // The centre, where the block and the win are written.
          { x: boxW / 2 - pos.x, y: boxH / 2 - pos.y, r: Math.min(boxW, boxH) * 0.2 },
        ],
        box: { left: -pos.x, top: -pos.y, right: boxW - pos.x, bottom: boxH - pos.y },
        at: pos, taken, header,
      })),
      token,
      badge('first', firstRank(view.first_night), dead || firstOver, 'ui.first_night'),
      badge('other', otherRank(view.other_nights), dead || firstNow, 'ui.other_nights'),
      el('b', { class: 'plaque' }, t('ui.seat', { seat: player.seat }), name ? el('i', {}, name) : null),
      showVote ? el('span', { class: 'vote', title: t('ui.vote_token'), role: 'img', 'aria-label': t('ui.vote_token') }) : null);
    seats.append(seat);
  });
  renderCentre(centre);
}

/** The character's name, straight across the bottom of the token, shrunk to fit. */
function tokenName(text) {
  const wide = [...text].reduce((n, c) => n + (c.charCodeAt(0) > 0x2e80 ? 1 : 0.55), 0);
  return el('span', { class: 'cname', style: `--fit:${Math.min(0.2, 0.74 / Math.max(1, wide)).toFixed(3)}` }, text);
}

function renderCentre(centre) {
  const view = S.state.view || {};
  const report = S.state.report || {};
  // The phase and the counts live in the cards; the centre keeps the block and the win.
  if (view.block) centre.append(el('div', { class: 'facts' }, t('ui.block', { player: view.block.player, votes: view.block.votes })));
  if (report.status === 'TERMINAL' && report.outcome && report.outcome.Won) {
    centre.append(el('div', { class: 'won' }, t('ui.team_wins', { team: report.outcome.Won.team })));
  }
}

/** The active events since the phase began (the last dusk or dawn): a night's choices stay until dawn, a day's until dusk. */
function phaseEvents() {
  const log = S.state.log || [];
  const active = S.state.active || [];
  const events = [];
  for (const seq of active) {
    const e = log[seq];
    if (!e || e.kind !== 'event') continue;
    if (e.event.type === 'Dusk' || e.event.type === 'Dawn') events.length = 0;
    else events.push(e);
  }
  return events;
}

/** Deaths in this phase and the one before it, each with whether it came by night. */
function recentDeaths() {
  const log = S.state.log || [];
  const out = [];
  // Walking back, a dusk is crossed into the day before it, a dawn into the night before it.
  let night = (S.state.view.phase || {}).kind === 'Night';
  let phases = 0;
  for (const seq of [...(S.state.active || [])].reverse()) {
    const e = log[seq];
    if (!e || e.kind !== 'event') continue;
    if (e.event.type === 'Dusk' || e.event.type === 'Dawn') {
      phases += 1;
      if (phases === 2) break;
      night = e.event.type === 'Dawn';
    } else if (e.event.type === 'Died') {
      out.push({ player: e.event.player, night });
    }
  }
  return out;
}

/** Tonight's order as a strip: each character in play that has a place tonight, the current one lit, those before it done. */
function nightStrip() {
  const phase = S.state.view && S.state.view.phase;
  if (!phase || phase.kind !== 'Night') return null;
  const key = phase.number === 1 ? 'first_night' : 'other_nights';
  const views = (S.state.view.players || []).filter(p => typeof p[key] === 'number');
  if (!views.length) return null;
  const rank = nightRanks(S.state.view.players, key);
  const awake = awakePlayers();
  const now = Math.min(...views.filter(p => awake.includes(p.player)).map(p => p[key]));
  const strip = el('ol', { class: 'strip', 'aria-label': t('ui.tonight') });
  for (const p of [...views].sort((a, b) => a[key] - b[key])) {
    const state = p[key] === now ? 'current' : p[key] < now ? 'done' : 'ahead';
    const seat = (playerById(p.player) || {}).seat;
    strip.append(el('li', { class: `${state}${p.life === 'Dead' ? ' dead' : ''}`, title: `${rank(p[key])}. ${charName(p.character)} · ${playerLabel(p.player)}` },
      el('b', {}, rank(p[key])), icon(p.thinks || p.character), el('span', {}, t('ui.seat', { seat }))));
  }
  return strip;
}
