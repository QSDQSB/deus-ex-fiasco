// The log, newest first, in three channels (public / told / actual) from the
// catalogue, and Go back to any point where the game rested (D40, D53).
'use strict';

function channels(type) {
  const e = entry(`events.${type}`);
  return e ? [].concat(e.channel) : [];
}

function recipients(event) {
  const e = entry(`events.${event.type}`);
  return e && e.recipient ? [].concat(event[e.recipient]) : [];
}

function shown(entryValue) {
  const { channel, recipient } = S.filter;
  if (entryValue.kind !== 'event') return channel === 'all';
  const chans = channels(entryValue.event.type);
  if (channel === 'all') return true;
  if (!chans.includes(channel)) return false;
  return channel !== 'told' || !recipient || recipients(entryValue.event).includes(recipient);
}

function logLine(e, active, fresh) {
  const left = !active.has(e.seq);
  const classes = [left ? 'left' : '', fresh.has(e.seq) ? 'fresh' : ''];
  let text;
  let rule = null;
  if (e.kind === 'event') {
    const chans = channels(e.event.type);
    classes.push(chans[0] || '');
    text = [t(`events.${e.event.type}`, e.event), ...chans.map(c => el('span', { class: 'chan' }, t(`channels.${c}`)))];
    rule = `#${e.seq} ${(e.rules || []).join(' ')}${e.causedBy != null ? ` ← #${e.causedBy}` : ''}`;
  } else if (e.kind === 'input') {
    classes.push('act');
    const answer = e.input.answer || {};
    text = t('ui.log_answer', { answer: entry(`answers.${answer.type}`) ? t(`answers.${answer.type}`) : answer.type });
  } else if (e.kind === 'branch') {
    classes.push('act');
    text = t('ui.log_branch', { to: e.branch.to });
  } else if (e.kind === 'override') {
    classes.push('act');
    text = t('ui.log_override', { reason: e.manual.reason });
  } else {
    return null;
  }
  return el('li', { class: classes.filter(Boolean).join(' ') },
    el('span', { class: 'dot' }),
    el('span', {}, text, left ? el('span', { class: 'tag' }, t('ui.left')) : null),
    rule ? el('span', { class: 'rule' }, rule) : null);
}

function renderFilters() {
  const bar = $('#filters');
  bar.replaceChildren();
  if (!S.state || !S.state.game) return;
  for (const channel of ['all', 'public', 'told', 'actual']) {
    bar.append(el('button', {
      'aria-pressed': S.filter.channel === channel ? 'true' : 'false',
      onclick: () => { S.filter.channel = channel; renderLog(); },
    }, channel === 'all' ? t('ui.all') : t(`channels.${channel}`)));
  }
  if (S.filter.channel === 'told') {
    const pick = el('select', { 'aria-label': t('ui.told_to'), onchange: ev => { S.filter.recipient = ev.target.value; renderLog(); } },
      el('option', { value: '' }, t('ui.everyone')));
    for (const p of S.state.players) pick.append(el('option', { value: p.id, selected: S.filter.recipient === p.id }, playerLabel(p.id)));
    bar.append(pick);
  }
}

function renderLog() {
  renderFilters();
  const list = $('#log');
  list.replaceChildren();
  if (!S.state || !S.state.game) return;
  const active = new Set(S.state.active || []);
  const fresh = new Set(((S.state.report && S.state.report.events) || []).map(e => e.seq));
  const log = S.state.log || [];
  for (let i = log.length - 1; i >= 0; i--) {
    const e = log[i];
    if (!shown(e)) continue;
    const line = logLine(e, active, fresh);
    if (line) list.append(line);
  }
}

/** Points the game rested at: an entry followed by an input, a branch or an override (D53). */
function restingPoints() {
  const log = S.state.log || [];
  const points = [];
  for (let i = 0; i + 1 < log.length; i++) {
    const next = log[i + 1];
    if (next.kind === 'input' || next.kind === 'branch' || next.kind === 'override') points.push({ to: i, next });
  }
  return points.reverse();
}

/**
 * The phase the game was in at entry `seq`, read from the record: the last dusk or dawn on the path that
 * leads to it (each entry's parent is the one before it, a branch's the entry it returned to, D53).
 */
function phaseAt(seq) {
  const log = S.state.log || [];
  for (let at = seq; at >= 0;) {
    const e = log[at];
    if (!e) break;
    if (e.kind === 'event' && e.event.type === 'Dawn') return { kind: 'Day', number: e.event.night };
    if (e.kind === 'event' && e.event.type === 'Dusk') return { kind: 'Night', number: e.event.night };
    at = e.kind === 'branch' && e.branch.to < at ? e.branch.to : at - 1;
  }
  return { kind: 'Setup' };
}

function openBack() {
  const dialog = $('#back-dialog');
  const log = S.state.log || [];
  const active = new Set(S.state.active || []);
  dialog.replaceChildren(el('h2', {}, t('ui.go_back_title')), el('p', { class: 'quiet' }, t('ui.go_back_help')));
  const list = el('ul', { class: 'list' });
  let heading = null;
  for (const { to, next } of restingPoints()) {
    // The points under the phase they rested in, newest first.
    const phase = phaseText(phaseAt(to));
    if (phase !== heading) {
      heading = phase;
      list.append(el('li', { class: 'eyebrow back-phase' }, phase));
    }
    let what = '';
    let label = 'ui.back_to';
    if (next.kind === 'input') {
      const asked = log.find(e => e.kind === 'decision' && e.decision.id === next.input.decision);
      what = asked ? t(`prompts.${asked.decision.prompt.type}`, asked.decision.prompt) : '';
    } else if (next.kind === 'override') {
      what = next.manual.reason;
      label = 'ui.back_before_override';
    } else {
      what = `#${next.branch.to}`;
      label = 'ui.back_before_branch';
    }
    list.append(el('li', {}, el('button', {
      onclick: async () => {
        dialog.close();
        await act('/api/branch', { stateVersion: S.state.stateVersion, to });
      },
    }, t(label, { what }), ' ', el('span', { class: 'rule' }, `#${to}`),
    active.has(to) ? null : el('span', { class: 'quiet' }, ` · ${t('ui.left')}`))));
  }
  if (!restingPoints().length) list.append(el('li', { class: 'quiet' }, t('ui.nothing_to_go_back_to')));
  dialog.append(list, el('div', { class: 'actions' }, el('button', { onclick: () => dialog.close() }, t('ui.cancel'))));
  dialog.showModal();
}
