// The town square: one token per seat, clockwise from the top, with the
// engine's statuses beside it, the owner's notes, and arrows for targeted
// abilities read from committed events.
'use strict';

/** Events that carry who acted on whom: [actor field, target field]. */
const ARROWS = {
  PoisonerChose: ['poisoner', 'target'],
  MonkChose: ['monk', 'target'],
  ImpAttacked: ['imp', 'target'],
  FortuneTellerChose: ['fortune_teller', 'players'],
  SlayerChose: ['slayer', 'target'],
  SlayerClaimWithoutAbility: ['player', 'target'],
  Nominated: ['nominator', 'nominee'],
  RavenkeeperChose: ['ravenkeeper', 'target'],
  ButlerChose: ['butler', 'target'],
};

/** Where seat `index` of `count` sits, in percent of the square. */
function seatPosition(index, count) {
  const angle = -Math.PI / 2 + (2 * Math.PI * index) / count;
  const radius = 39;
  return { x: 50 + radius * Math.cos(angle), y: 50 + radius * Math.sin(angle) };
}

function viewOf(id) {
  return ((S.state.view && S.state.view.players) || []).find(p => p.player === id);
}

/** The marks beside a player: the engine's statuses, what they were told, the owner's notes. */
function marks(player, view) {
  const out = [];
  if (Array.isArray(view.statuses)) {
    for (const s of view.statuses) {
      if (s.kind === 'DeadVoteUsed') continue; // drawn as the missing vote token
      // A status set by override has no causing player or character (D93).
      const cause = s.by ? s.by : (s.character ? null : t('statuses.ByOverride'));
      out.push(el('span', { class: 'mark', title: cause ? t('ui.status_by', { status: t(`statuses.${s.kind}`), by: cause }) : t(`statuses.${s.kind}`) },
        s.character ? icon(s.character) : null, t(`statuses.${s.kind}`)));
    }
  } else if (view.poisoned_by) {
    // Before the view lists statuses, the poisoning it already carries.
    const poisoner = viewOf(view.poisoned_by);
    out.push(el('span', { class: 'mark', title: t('ui.status_by', { status: t('statuses.Poisoned'), by: view.poisoned_by }) },
      icon(poisoner ? poisoner.character : 'poisoner'), t('statuses.Poisoned')));
  }
  if (view.thinks) {
    out.push(el('span', { class: 'mark', title: t('statuses.Thinks', { character: view.thinks }) },
      icon(view.thinks), t('statuses.Thinks', { character: view.thinks })));
  }
  // Information given, kept from the night it was given until the next dusk.
  const phase = S.state.view.phase;
  for (const told of S.state.view.told || []) {
    if (told.recipient !== player.id || !phase || told.phase.number !== phase.number) continue;
    const e = entry(`events.${told.event.type}`);
    const label = e && e.short ? fill(e.short[S.lang], told.event) : t(`events.${told.event.type}`, told.event);
    out.push(el('span', { class: 'mark told', title: t(`events.${told.event.type}`, told.event) }, icon(told.character), label));
  }
  for (const note of S.state.notes || []) {
    if (note.player !== player.id) continue;
    out.push(el('span', {
      class: 'mark note', draggable: 'true', title: t('ui.note_hint'),
      ondragstart: e => e.dataTransfer.setData('text/note', note.id),
      onclick: e => { e.stopPropagation(); openSeat(player.id); },
    }, note.icon ? icon(note.icon) : null, note.label));
  }
  return out;
}

function renderBoard() {
  const seats = $('#seats');
  const centre = $('#centre');
  seats.replaceChildren();
  centre.replaceChildren();
  $('#arrow-layer').replaceChildren();
  const state = S.state;
  if (!state || !state.game) return;
  const players = [...state.players].sort((a, b) => a.seat - b.seat);
  const size = Math.max(48, Math.min(92, Math.round($('#square').clientWidth / (players.length * 0.62 + 2))));
  const options = seatOptions(); // set by the answer being built, or null
  const chosen = chosenSeats();
  players.forEach((player, index) => {
    const view = viewOf(player.id) || {};
    const pos = seatPosition(index, players.length);
    const classes = ['seat'];
    if (view.alignment) classes.push(view.alignment.toLowerCase());
    if (view.life === 'Dead') classes.push('dead');
    if (options) classes.push(options.includes(player.id) ? 'option' : 'inactive');
    if (chosen.includes(player.id)) classes.push('chosen');
    const usedVote = Array.isArray(view.statuses) && view.statuses.some(s => s.kind === 'DeadVoteUsed');
    const showVote = view.life === 'Dead' && Array.isArray(view.statuses) && !usedVote;
    const block = state.view.block && state.view.block.player === player.id;
    const name = (state.names && state.names[player.id]) || String(player.seat);
    const token = el('button', {
      class: 'token',
      'aria-label': `${playerLabel(player.id)} · ${charName(view.character)}`,
      title: S.chars[view.character] ? S.chars[view.character][`ability_${S.lang}`] : null,
      onclick: () => (options ? pickSeat(player.id) : openSeat(player.id)),
      onmouseenter: () => { if (options) { S.hover = player.id; drawArrows(); } },
      onmouseleave: () => { if (S.hover === player.id) { S.hover = null; drawArrows(); } },
    },
      view.character ? icon(view.character) : null,
      el('span', { class: 'shroud', title: t('ui.dead') }),
      showVote ? el('span', { class: 'vote', title: t('ui.vote_token') }) : null,
      block ? el('span', { class: 'block-mark' }, t('ui.on_block', { votes: state.view.block.votes })) : null);
    const seat = el('div', {
      class: classes.join(' '), style: `left:${pos.x}%;top:${pos.y}%;--size:${size}px`, 'data-player': player.id,
      ondragover: e => { e.preventDefault(); seat.classList.add('drop'); },
      ondragleave: () => seat.classList.remove('drop'),
      ondrop: e => { e.preventDefault(); seat.classList.remove('drop'); moveNote(e.dataTransfer.getData('text/note'), player.id); },
    },
      token,
      el('div', { class: 'label' }, el('b', {}, name),
        el('span', {}, view.character ? charName(view.character) : '')),
      el('div', { class: 'marks' }, marks(player, view)));
    seats.append(seat);
  });
  renderCentre(centre);
  drawArrows();
}

function renderCentre(centre) {
  const view = S.state.view || {};
  const report = S.state.report || {};
  if (view.phase) centre.append(el('div', { class: 'big' }, phaseText(view.phase)));
  const facts = [];
  if (view.alive !== undefined) facts.push(el('div', {}, el('b', {}, view.alive), ' ', t('ui.alive')));
  if (view.votes_needed !== undefined) facts.push(el('div', {}, el('b', {}, view.votes_needed), ' ', t('ui.votes_needed')));
  if (view.block) facts.push(el('div', {}, t('ui.block', { player: view.block.player, votes: view.block.votes })));
  if (facts.length) centre.append(el('div', { class: 'facts' }, facts));
  if (report.status === 'TERMINAL' && report.outcome && report.outcome.Won) {
    centre.append(el('div', { class: 'won' }, t('ui.team_wins', { team: report.outcome.Won.team })));
  }
}

/** The active events since the phase began (the last dusk or dawn): a night's arrows stay until dawn, a day's until dusk. */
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

function arrowPath(from, to) {
  const players = [...S.state.players].sort((a, b) => a.seat - b.seat);
  const at = id => seatPosition(players.findIndex(p => p.id === id), players.length);
  const a = at(from), b = at(to);
  if (from === to) {
    // A player choosing themself: a small loop outside the seat.
    const ox = (a.x - 50) * 0.22, oy = (a.y - 50) * 0.22;
    return `M${a.x} ${a.y} C${a.x + ox + oy} ${a.y + oy - ox} ${a.x + ox - oy} ${a.y + oy + ox} ${a.x} ${a.y}`;
  }
  // Stop short of the token's centre, and bow the curve toward the middle.
  const dx = b.x - a.x, dy = b.y - a.y, length = Math.hypot(dx, dy);
  const inset = Math.min(6, length / 3);
  const sx = a.x + (dx / length) * inset, sy = a.y + (dy / length) * inset;
  const ex = b.x - (dx / length) * inset, ey = b.y - (dy / length) * inset;
  const mx = (sx + ex) / 2 + (50 - (sx + ex) / 2) * 0.25, my = (sy + ey) / 2 + (50 - (sy + ey) / 2) * 0.25;
  return `M${sx} ${sy} Q${mx} ${my} ${ex} ${ey}`;
}

function drawArrows() {
  const layer = $('#arrow-layer');
  layer.replaceChildren();
  if (!S.state || !S.state.game) return;
  const fresh = new Set(((S.state.report && S.state.report.events) || []).map(e => e.seq));
  const svg = (d, cls) => {
    const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    path.setAttribute('d', d);
    path.setAttribute('class', cls);
    layer.append(path);
  };
  for (const e of phaseEvents()) {
    const spec = ARROWS[e.event.type];
    if (!spec) continue;
    const targets = [].concat(e.event[spec[1]]);
    for (const target of targets) {
      if (!playerById(e.event[spec[0]]) || !playerById(target)) continue;
      // Animated once, on arrival; faint afterwards until the phase ends.
      const arriving = fresh.has(e.seq) && !S.animated.has(`${e.seq}:${target}`);
      if (arriving) S.animated.add(`${e.seq}:${target}`);
      svg(arrowPath(e.event[spec[0]], target), `arrow k-${e.event.type}${arriving ? ' new' : ''}`);
    }
  }
  // While choosing, the chosen and the hovered seat preview the arrow from the actor.
  for (const [actor, target] of previewArrows()) {
    if (playerById(actor) && playerById(target)) svg(arrowPath(actor, target), 'arrow preview');
  }
}
