// The town square: one token per seat, clockwise from the top, and around
// each token its reminder tokens, as on a physical grimoire: the engine's
// statuses with the character that caused them, what each player was told
// (placed where the Storyteller would place it), the phase's choices, and the
// owner's notes.
'use strict';

/** Choices the engine committed this phase, drawn on their targets: [actor field, target field, reminder]. */
const CHOICES = {
  PoisonerChose: ['poisoner', 'target', 'Chosen'],
  MonkChose: ['monk', 'target', 'Chosen'],
  ImpAttacked: ['imp', 'target', 'Attacked'],
  FortuneTellerChose: ['fortune_teller', 'players', 'Chosen'],
  SlayerChose: ['slayer', 'target', 'Shot'],
  SlayerClaimWithoutAbility: ['player', 'target', 'Shot'],
  Nominated: ['nominator', 'nominee', 'Nominee'],
  RavenkeeperChose: ['ravenkeeper', 'target', 'Chosen'],
  ButlerChose: ['butler', 'target', 'Chosen'],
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

/**
 * Every player's reminder tokens: { icon, caption, value, title, kind } by player id.
 * kind: status (the actual state), told (information given), choice, note.
 */
function reminders() {
  const out = new Map(S.state.players.map(p => [p.id, []]));
  const add = (player, r) => { if (out.has(player)) out.get(player).push(r); };
  const causes = new Set(); // "actor>target" already shown by a status, so its choice is not repeated
  for (const view of S.state.view.players || []) {
    if (Array.isArray(view.statuses)) {
      for (const s of view.statuses) {
        if (s.kind === 'DeadVoteUsed') continue; // drawn as the missing vote token
        if (s.by) causes.add(`${s.by}>${view.player}`);
        // A status set by override has no causing player or character (D93).
        const cause = s.by ? s.by : (s.character ? null : t('statuses.ByOverride'));
        add(view.player, { kind: 'status', icon: s.character, caption: t(`statuses.${s.kind}`),
          title: cause ? t('ui.status_by', { status: t(`statuses.${s.kind}`), by: cause }) : t(`statuses.${s.kind}`) });
      }
    } else if (view.poisoned_by) {
      // Before the view lists statuses, the poisoning it already carries.
      const poisoner = viewOf(view.poisoned_by);
      causes.add(`${view.poisoned_by}>${view.player}`);
      add(view.player, { kind: 'status', icon: poisoner ? poisoner.character : 'poisoner', caption: t('statuses.Poisoned'),
        title: t('ui.status_by', { status: t('statuses.Poisoned'), by: view.poisoned_by }) });
    }
    if (view.thinks) {
      add(view.player, { kind: 'status', icon: view.thinks, caption: t('statuses.Thinks', { character: view.thinks }),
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
      add(ev.shown.marked, { kind: 'told', icon: told.character, caption: charName(ev.shown.character), title });
      add(ev.shown.wrong, { kind: 'told', icon: told.character, caption: t('reminders.Wrong'), title });
    } else if (Array.isArray(ev.bluffs)) {
      for (const bluff of ev.bluffs) add(told.recipient, { kind: 'told', icon: bluff, caption: t('reminders.Bluff'), title });
    } else if (short.length <= 3) {
      // A number or a yes / no: the value itself, large, on the recipient.
      add(told.recipient, { kind: 'told', icon: told.character, value: short, caption: charName(told.character), title });
    } else {
      add(told.recipient, { kind: 'told', icon: told.character, caption: short, title });
    }
  }
  for (const e of phaseEvents()) {
    const spec = CHOICES[e.event.type];
    if (!spec) continue;
    const actor = e.event[spec[0]];
    const actorView = viewOf(actor);
    const title = t(`events.${e.event.type}`, e.event);
    for (const target of [].concat(e.event[spec[1]])) {
      if (causes.has(`${actor}>${target}`)) continue;
      add(target, { kind: 'choice', icon: actorView && actorView.character, caption: t(`reminders.${spec[2]}`), title });
    }
    if (e.event.type === 'Nominated') add(actor, { kind: 'choice', icon: actorView && actorView.character, caption: t('reminders.Nominator'), title });
  }
  for (const note of S.state.notes || []) {
    add(note.player, { kind: 'note', icon: note.icon, caption: note.label, title: t('ui.note_hint'), note });
  }
  return out;
}

/** A player's reminder tokens, fanned out on the side of the token facing the centre. */
function reminderTokens(player, list, angle, size) {
  const d = Math.round(Math.max(22, Math.min(50, size * 0.55)));
  // Too little room for captions: the disc alone, its words on hover.
  const small = d < 34;
  const inward = angle + Math.PI;
  const out = [];
  let ring = 0, placed = 0;
  list.forEach((r, i) => {
    const radius = size / 2 + d / 2 + 12 + ring * (d + 14);
    const step = (d * (small ? 1.1 : 1.55)) / radius;
    const perRing = Math.max(1, Math.floor((Math.PI * 1.1) / step) + 1);
    const inRing = Math.min(perRing, list.length - placed);
    const k = i - placed;
    const a = inward + (k - (inRing - 1) / 2) * step;
    if (k + 1 >= perRing) { ring += 1; placed = i + 1; }
    const x = Math.round(radius * Math.cos(a)), y = Math.round(radius * Math.sin(a));
    const attrs = { class: `rem ${r.kind}${small ? ' small' : ''}`, title: r.title, style: `--d:${d}px;transform:translate(${x}px,${y}px)` };
    if (r.note) {
      Object.assign(attrs, {
        draggable: 'true',
        ondragstart: e => e.dataTransfer.setData('text/note', r.note.id),
        onclick: e => { e.stopPropagation(); openSeat(player); },
      });
    }
    out.push(el('span', attrs,
      el('span', { class: 'disc' }, r.icon ? icon(r.icon) : el('span', { class: 'glyph' }, '✎')),
      r.value ? el('b', { class: 'value' }, r.value) : null,
      r.caption ? el('span', { class: 'cap' }, r.caption) : null));
  });
  return out;
}

function renderBoard() {
  const seats = $('#seats');
  const centre = $('#centre');
  seats.replaceChildren();
  centre.replaceChildren();
  const state = S.state;
  if (!state || !state.game) return;
  const players = [...state.players].sort((a, b) => a.seat - b.seat);
  const size = Math.max(40, Math.min(92, Math.round($('#square').clientWidth / (players.length * 0.62 + 2))));
  const options = seatOptions(); // set by the answer being built, or null
  const chosen = chosenSeats();
  const marks = reminders();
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
    const name = state.names && state.names[player.id];
    const token = el('button', {
      class: 'token',
      'aria-label': `${playerLabel(player.id)} · ${charName(view.character)}`,
      title: S.chars[view.character] ? S.chars[view.character][`ability_${S.lang}`] : null,
      onclick: () => (options ? pickSeat(player.id) : openSeat(player.id)),
    },
      view.character ? icon(view.character) : null,
      view.character ? el('span', { class: 'cname' }, charName(view.character)) : null,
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
      el('b', { class: 'plaque' }, player.seat, name ? el('i', {}, name) : null),
      el('div', { class: 'rems' }, reminderTokens(player.id, marks.get(player.id) || [], -Math.PI / 2 + (2 * Math.PI * index) / players.length, size)));
    seats.append(seat);
  });
  renderCentre(centre);
}

function renderCentre(centre) {
  const view = S.state.view || {};
  const report = S.state.report || {};
  // The counts live in the header's stat bar; the centre keeps the phase and the block.
  if (view.phase) centre.append(el('div', { class: 'big' }, phaseText(view.phase)));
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
