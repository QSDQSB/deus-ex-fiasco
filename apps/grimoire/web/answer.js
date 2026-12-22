// The "Now" panel: the pending decision, answered by a control that fits its
// options. Only what the prompt offers is clickable; the engine still checks
// every answer, and any prompt without a control here gets a raw JSON box.
'use strict';

const ALL = p => S.state.players.map(x => x.id);

/**
 * For each prompt type, the answers it takes. Each answer is its `type` and
 * its fields, each filled from the prompt:
 *   seat: list            one player of prompt[list]
 *   seats: list, n        exactly n players (n absent: any number)
 *   pick: list            one value of prompt[list] (as: 'char' draws a character)
 *   picks: list           several values
 *   oneOfTwo: list        the marked player, their character, and the wrong player
 * `if` names a prompt flag that offers the answer; `from` a field holding who acts.
 */
const FORMS = {
  CloseEyes: [{ type: 'EyesClosed' }],
  ShowMinionInfo: [{ type: 'MinionInfoShown' }],
  ShowDemonInfo: [{ type: 'DemonInfoShown', fields: { bluffs: { picks: 'options', as: 'char' } } }],
  OpenNominations: [{ type: 'OpenNominations' }],
  NominationsOpen: [
    { type: 'Nominated', fields: { nominator: { seat: 'nominators' }, nominee: { seat: 'nominees', from: 'nominator' } } },
    { type: 'CloseNominations' },
  ],
  RecordVote: [{ type: 'Voted', fields: { voters: { seats: 'may_vote' } } }],
  AnnounceWin: [{ type: 'WinAnnounced' }],
  PendingAtWin: [{ type: 'ResolvePendingFirst' }, { type: 'EndNow' }],
  ChooseDeathTriggerTiming: [{
    type: 'DeathTriggerTimingChosen',
    fields: { timing: { pick: p => (p.night_order_place_open ? ['AtOnce', 'AtNightOrderPlace'] : ['AtOnce']) } },
  }],
  OrderInformationAbilities: [{ type: 'InformationAbilitiesOrdered', fields: { order: { seats: 'players' } } }],
  ButlerChooses: [{ type: 'ButlerChose', fields: { target: { seat: 'options' } } }],
  ChefToldBeforehand: [{ type: 'ChefToldBeforehand', fields: { told: { pick: () => [true, false] } } }],
  ChefLearns: [{ type: 'ChefShown', fields: { number: { pick: 'options' } } }],
  EmpathLearns: [{ type: 'EmpathShown', fields: { number: { pick: 'options' } } }],
  ChooseRedHerring: [{ type: 'RedHerringChosen', fields: { player: { seat: 'options' } } }],
  FortuneTellerChooses: [{ type: 'FortuneTellerChose', fields: { players: { seats: 'options', n: 2 } } }],
  FortuneTellerLearns: [{ type: 'FortuneTellerShown', fields: { result: { pick: 'options' } } }],
  ImpChooses: [{ type: 'ImpAttacked', fields: { target: { seat: 'options' } } }],
  ChooseNewImp: [{ type: 'NewImpChosen', fields: { player: { seat: 'options' } } }],
  ShowNewImp: [{ type: 'NewImpShown' }],
  InvestigatorLearns: [
    { type: 'InvestigatorShown', fields: { shown: { oneOfTwo: 'options' } } },
    { type: 'InvestigatorShownNoMinions', if: 'no_minions' },
  ],
  SpyMinionRegistration: [{ type: 'SpyRegisteredMinion', fields: { registered: { pick: 'options' } } }],
  LibrarianLearns: [
    { type: 'LibrarianShown', fields: { shown: { oneOfTwo: 'options' } } },
    { type: 'LibrarianShownZero', if: 'zero' },
  ],
  MayorWouldDie: [{ type: 'MayorDies' }, { type: 'SubstituteDies', fields: { player: { seat: 'options' } } }],
  MonkChooses: [{ type: 'MonkChose', fields: { target: { seat: 'options' } } }],
  PoisonerChooses: [{ type: 'PoisonerChose', fields: { target: { seat: 'options' } } }],
  RavenkeeperChooses: [{ type: 'RavenkeeperChose', fields: { target: { seat: 'options' } } }],
  RavenkeeperLearns: [{ type: 'RavenkeeperShown', fields: { character: { pick: 'options', as: 'char' } } }],
  RecluseAlignmentRegistration: [{ type: 'RecluseRegisteredAlignment', fields: { alignment: { pick: 'options' } } }],
  RecluseCharacterRegistration: [{ type: 'RecluseRegisteredCharacter', fields: { character: { pick: 'options', as: 'char' } } }],
  ShowScarletWomanDemon: [{ type: 'ScarletWomanShownDemon' }],
  ShowChange: [{ type: 'ChangeShown' }],
  ShowSpyGrimoire: [{ type: 'SpyShownGrimoire', fields: { shown: { pick: 'options' } } }],
  SpyAlignmentRegistration: [{ type: 'SpyRegisteredAlignment', fields: { alignment: { pick: 'options' } } }],
  SpyCharacterRegistration: [{ type: 'SpyRegisteredCharacter', fields: { character: { pick: 'options', as: 'char' } } }],
  UndertakerLearns: [{ type: 'UndertakerShown', fields: { character: { pick: 'options', as: 'char' } } }],
  UndertakerShowNothing: [{ type: 'UndertakerShownNothing' }],
  WasherwomanLearns: [{ type: 'WasherwomanShown', fields: { shown: { oneOfTwo: 'options' } } }],
};

/** D77, D81: anyone may claim a Slayer shot during the day, as the answer to the pending day decision. */
const SLAYER = { type: 'SlayerShot', fields: { player: { seat: ALL }, target: { seat: ALL, from: 'player' } } };

function listOf(prompt, source) {
  if (typeof source === 'function') return source(prompt);
  return Array.isArray(prompt[source]) ? prompt[source] : [];
}

/** The fields of an answer, as the controls fill them, given what is chosen so far. */
function leaves(alt, prompt, values) {
  const out = [];
  for (const [key, f] of Object.entries(alt.fields || {})) {
    if (f.seat) out.push({ key, kind: 'seat', options: listOf(prompt, f.seat), from: f.from });
    else if (f.seats) out.push({ key, kind: 'seats', options: listOf(prompt, f.seats), n: f.n });
    else if (f.pick) out.push({ key, kind: 'pick', options: listOf(prompt, f.pick), as: f.as });
    else if (f.picks) out.push({ key, kind: 'picks', options: listOf(prompt, f.picks), as: f.as });
    else if (f.oneOfTwo) {
      const options = listOf(prompt, f.oneOfTwo);
      const marked = values[`${key}.marked`];
      const option = options.find(o => o.marked === marked);
      out.push({ key: `${key}.marked`, kind: 'seat', options: options.map(o => o.marked) });
      out.push({ key: `${key}.character`, kind: 'pick', as: 'char', options: option ? option.characters : [] });
      out.push({ key: `${key}.wrong`, kind: 'seat', options: ALL().filter(p => p !== marked) });
    }
  }
  return out;
}

function complete(leaf, values) {
  const v = values[leaf.key];
  if (leaf.kind === 'seats') return leaf.n ? (v || []).length === leaf.n : true;
  if (leaf.kind === 'picks') return (v || []).length > 0;
  return v !== undefined;
}

/** The answer JSON from the chosen values: `shown.marked` becomes `{ shown: { marked } }`. */
function build(alt, values) {
  const answer = { type: alt.type };
  for (const [key, value] of Object.entries(values)) {
    const path = key.split('.');
    let node = answer;
    for (const part of path.slice(0, -1)) node = node[part] = node[part] || {};
    node[path[path.length - 1]] = value;
  }
  for (const [key, f] of Object.entries(alt.fields || {})) {
    if ((f.seats || f.picks) && answer[key] === undefined) answer[key] = [];
  }
  return answer;
}

// ---- The answer being built ---------------------------------------------

function selectedDecision() {
  const pending = (S.state && S.state.pending) || [];
  return pending.find(d => S.selected === d.id) || pending[0];
}

/** The form being filled: { decision, alt, values, field }, or null. */
function formParts() {
  const f = S.form;
  if (!f) return null;
  const decision = (S.state.pending || []).find(d => d.id === f.decision);
  if (!decision) return null;
  const alt = f.slayer ? SLAYER : (FORMS[decision.prompt.type] || []).find(a => a.type === f.type);
  if (!alt) return null;
  const all = leaves(alt, decision.prompt, f.values);
  const seatLeaves = all.filter(l => l.kind === 'seat' || l.kind === 'seats');
  // Once every seat is chosen, the last seat field stays active, so a click changes it.
  const active = seatLeaves.find(l => l.key === f.field) || seatLeaves.find(l => !complete(l, f.values))
    || seatLeaves[seatLeaves.length - 1];
  return { decision, alt, leaves: all, active };
}

function seatOptions() {
  const parts = formParts();
  return parts && parts.active ? parts.active.options : null;
}

function chosenSeats() {
  const parts = formParts();
  if (!parts) return [];
  return parts.leaves
    .filter(l => l.kind === 'seat' || l.kind === 'seats')
    .flatMap(l => [].concat(S.form.values[l.key] || []));
}

/** With nothing chosen yet, the first answer that has fields is the one being built, so the circle shows its options. */
function ensureForm() {
  const decision = S.state && S.state.game ? selectedDecision() : null;
  if (!decision) { S.form = null; return; }
  if (S.form && (S.state.pending || []).some(d => d.id === S.form.decision)) return;
  const alt = (FORMS[decision.prompt.type] || []).find(a => a.fields && (!a.if || decision.prompt[a.if]));
  S.form = null;
  if (alt) startForm(decision, alt, false);
}

function startForm(decision, alt, slayer) {
  if (!S.form || S.form.decision !== decision.id || S.form.type !== alt.type || !!S.form.slayer !== !!slayer) {
    S.form = { decision: decision.id, type: alt.type, slayer: !!slayer, values: {}, field: null };
  }
}

function setValue(leaf, value) {
  const values = S.form.values;
  if (leaf.kind === 'seats' || leaf.kind === 'picks') {
    const list = values[leaf.key] || [];
    if (list.includes(value)) values[leaf.key] = list.filter(v => v !== value);
    else if (!leaf.n || list.length < leaf.n) values[leaf.key] = [...list, value];
  } else {
    values[leaf.key] = values[leaf.key] === value ? undefined : value;
    if (values[leaf.key] === undefined) delete values[leaf.key];
    // A new marked player changes which characters and wrong players are offered.
    if (leaf.key.endsWith('.marked')) {
      const base = leaf.key.slice(0, -'.marked'.length);
      delete values[`${base}.character`];
      if (values[`${base}.wrong`] === value) delete values[`${base}.wrong`];
    }
  }
  S.form.field = leaf.kind === 'seats' ? leaf.key : null;
  render();
}

function pickSeat(player) {
  const parts = formParts();
  if (parts && parts.active && parts.active.options.includes(player)) setValue(parts.active, player);
}

async function send(decision, answer) {
  await act('/api/answer', { decision: decision.id, stateVersion: S.state.stateVersion, answer });
}

// ---- Drawing --------------------------------------------------------------

function choiceButton(leaf, value, pressed, onclick) {
  const label = leaf.as === 'char' ? [icon(value), charName(value)]
    : leaf.kind === 'seat' || leaf.kind === 'seats' ? playerLabel(value)
      : show(value, leaf.key.split('.').pop());
  return el('button', { 'aria-pressed': pressed ? 'true' : 'false', onclick }, label);
}

/** One answer's controls; `solo`: the prompt's only answer, whose title would repeat the prompt. */
function altCard(decision, alt, slayer, solo) {
  const prompt = decision.prompt;
  const card = el('div', { class: solo ? 'alt solo' : 'alt' });
  const editing = S.form && S.form.decision === decision.id && S.form.type === alt.type && !!S.form.slayer === !!slayer;
  const values = editing ? S.form.values : {};
  const all = leaves(alt, prompt, values);
  if (!all.length) {
    // An answer with nothing to choose: one button, which is the confirmation.
    card.className = 'actions';
    card.append(el('button', { class: 'primary', onclick: () => send(decision, { type: alt.type }) }, t(`answers.${alt.type}`)));
    return card;
  }
  if (!solo) card.append(el('h3', {}, t(`answers.${alt.type}`)));
  const active = editing ? formParts().active : null;
  for (const leaf of all) {
    const field = el('div', { class: 'field' }, el('span', { class: 'eyebrow' },
      t(`fields.${leaf.key.split('.').pop()}`),
      leaf.n ? ` (${(values[leaf.key] || []).length}/${leaf.n})` : ''));
    const row = el('div', { class: 'choices' });
    const chosen = [].concat(values[leaf.key] === undefined ? [] : values[leaf.key]);
    for (const option of leaf.options) {
      row.append(choiceButton(leaf, option, chosen.includes(option), () => {
        startForm(decision, alt, slayer);
        setValue(leaves(alt, prompt, S.form.values).find(l => l.key === leaf.key), option);
      }));
    }
    if (!leaf.options.length) row.append(el('span', { class: 'quiet' }, t('ui.choose_first')));
    if (active && active.key === leaf.key) field.classList.add('active');
    field.append(row);
    card.append(field);
  }
  const ready = editing && all.every(l => complete(l, values));
  card.append(el('div', { class: 'actions' },
    el('button', { class: 'primary', disabled: !ready, onclick: () => send(decision, build(alt, values)) }, t('ui.confirm')),
    editing ? el('button', { onclick: () => { S.form = null; render(); } }, t('ui.clear')) : null));
  return card;
}

/** The recorded rulings on any rule the stop cites, oldest first. */
function earlierRulings(diagnostics) {
  const rules = new Set(diagnostics.map(d => d.rule).filter(Boolean));
  const rulings = ((S.state.view && S.state.view.rulings) || []).filter(r => rules.has(r.rule));
  if (!rulings.length) return [];
  return [el('h4', {}, t('ui.earlier_rulings')),
    // The Storyteller's own words, as typed: not looked up in the catalogue.
    ...rulings.map(r => el('p', {}, el('span', { class: 'rule' }, `${r.rule} `), el('strong', {}, r.question), ' ', r.ruling))];
}

function banners(now) {
  const state = S.state;
  if (S.error) {
    now.append(el('div', { class: 'banner refused' }, el('h3', {}, t(`errors.${S.error.error}`)),
      S.error.detail ? el('p', {}, S.error.detail) : null,
      ...(S.error.diagnostics || []).map(d => el('p', {}, diagnosticText(d)))));
  }
  if (!state || !state.game) return;
  if (state.saveError) now.append(el('div', { class: 'banner stop' }, el('h3', {}, t('ui.save_failed')), el('p', {}, state.saveError)));
  const report = state.report || {};
  if (report.accepted === false) {
    now.append(el('div', { class: 'banner refused' }, el('h3', {}, t('ui.refused')),
      ...(report.diagnostics || []).map(d => el('p', {}, diagnosticText(d)))));
  }
  if (report.status === 'BLOCKED') {
    now.append(el('div', { class: 'banner stop', role: 'alert' }, el('h3', {}, t('ui.stopped')),
      // The engine's own words, both languages, stay on hover: the page shows one half of them.
      ...(report.diagnostics || []).map(d => el('p', { title: d.message }, diagnosticText(d), d.rule ? el('span', { class: 'rule' }, ` ${d.rule}`) : null)),
      // Rulings recorded at earlier stops on the same rule (GEN-ST-KEEP-RULING):
      // shown, never applied; whether it is the same question is the Storyteller's call.
      ...earlierRulings(report.diagnostics || []),
      el('p', { class: 'quiet' }, t('ui.stopped_help')),
      // The two ways on, where the eye already is (the menu holds them too).
      el('div', { class: 'actions' },
        el('button', { class: 'primary', onclick: openOverride }, t('ui.override')),
        el('button', { onclick: openBack }, t('ui.go_back')))));
  }
  if (report.status === 'TERMINAL') {
    const team = report.outcome && report.outcome.Won ? report.outcome.Won.team : null;
    now.append(el('div', { class: 'banner won' }, el('h3', {}, team ? t('ui.team_wins', { team }) : t('ui.game_over'))));
  }
}

function renderNow() {
  const now = $('#now');
  now.replaceChildren();
  const state = S.state;
  const phase = state && state.game && state.view && state.view.phase;
  now.classList.toggle('folded', S.cardHidden);
  now.classList.toggle('n1', !!phase && phase.kind === 'Night' && phase.number === 1);
  // The card's head: the phase, and a fold that keeps the board clear.
  now.append(el('div', { class: 'card-head' },
    el('h2', { class: 'phase-title' }, phase ? phaseText(phase) : t('ui.title')),
    el('button', {
      class: 'fold', 'aria-expanded': String(!S.cardHidden), title: t(S.cardHidden ? 'ui.show_card' : 'ui.hide_card'),
      'aria-label': t(S.cardHidden ? 'ui.show_card' : 'ui.hide_card'),
      onclick: () => { S.cardHidden = !S.cardHidden; render(); },
    }, S.cardHidden ? '«' : '»')));
  banners(now);
  if (!state || !state.game) return;
  const strip = nightStrip();
  if (strip) now.append(strip);
  const pending = state.pending || [];
  if (!pending.length) return;
  if (S.cardHidden) {
    const d = selectedDecision();
    now.append(el('p', { class: 'folded-prompt' }, t(`prompts.${d.prompt.type}`, d.prompt)));
    return;
  }
  if (pending.length > 1) {
    const list = el('div', { class: 'decisions', role: 'radiogroup' }, el('span', { class: 'eyebrow' }, t('ui.several_pending')));
    for (const d of pending) {
      list.append(el('button', {
        role: 'radio', 'aria-pressed': d === selectedDecision() ? 'true' : 'false',
        onclick: () => { S.selected = d.id; S.form = null; render(); },
      }, t(`prompts.${d.prompt.type}`, d.prompt)));
    }
    now.append(list);
  }
  const decision = selectedDecision();
  const prompt = decision.prompt;
  const asked = t(`prompts.${prompt.type}`, prompt);
  now.append(el('h3', { class: 'prompt' }, asked));
  // Who is asked, only when the prompt does not already name them; then who decides and the rule, quietly.
  if (decision.owner && decision.owner.role === 'player' && !asked.includes(playerLabel(decision.owner.player))) {
    now.append(el('div', { class: 'who' }, t('ui.asked_of', { player: decision.owner.player })));
  }
  now.append(el('div', { class: 'meta' }, t(`kinds.${decision.kind}`), ' ', el('span', { class: 'rule' }, decision.rule)));
  const showRow = showButtons(decision);
  if (showRow) now.append(showRow);
  const forms = (FORMS[prompt.type] || []).filter(alt => !alt.if || prompt[alt.if]);
  for (const alt of forms) now.append(altCard(decision, alt, false, forms.length === 1));

  // Any answer as JSON: the fallback for prompts without a control.
  const raw = el('textarea', { spellcheck: 'false' }, JSON.stringify({ type: (forms[0] || {}).type || '' }));
  now.append(el('details', { class: 'raw', open: forms.length ? null : true },
    el('summary', {}, forms.length ? t('ui.raw_answer') : t('ui.no_control')),
    el('pre', { class: 'rule' }, JSON.stringify(prompt)),
    raw,
    el('div', { class: 'actions' }, el('button', {
      onclick: () => {
        let answer;
        try { answer = JSON.parse(raw.value); } catch (error) { S.error = { error: 'bad_json', detail: String(error) }; render(); return; }
        send(decision, answer);
      },
    }, t('ui.send')))));

  // The Slayer shot is offered all day (or always, while the view has no phase); the engine decides.
  if (!phase || phase.kind === 'Day') {
    const editing = S.form && S.form.slayer;
    now.append(el('details', { class: 'slayer', open: editing ? true : null },
      el('summary', { class: 'eyebrow' }, t('ui.slayer_title')),
      altCard(decision, SLAYER, true)));
  }
}
