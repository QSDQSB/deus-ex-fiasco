// The owner's own marks: display names and notes. Neither is ever sent to
// the engine; both are saved with the game. And the Override dialog (D35, D38).
'use strict';

async function saveNotes(notes) {
  await act('/api/notes', { notes });
}

function moveNote(id, player) {
  const notes = (S.state.notes || []).map(n => (n.id === id ? { ...n, player } : n));
  if (id) saveNotes(notes);
}

function openSeat(player) {
  const dialog = $('#seat-dialog');
  const view = viewOf(player) || {};
  const name = el('input', { type: 'text', value: (S.state.names || {})[player] || '', placeholder: String(playerById(player).seat) });
  const label = el('input', { type: 'text', placeholder: t('ui.note_label') });
  const iconPick = el('select', {}, el('option', { value: '' }, t('ui.note_no_icon')));
  for (const c of S.state.characters) iconPick.append(el('option', { value: c.id }, c[S.lang]));
  const notes = (S.state.notes || []).filter(n => n.player === player);
  dialog.replaceChildren(
    el('h2', {}, playerLabel(player), view.character ? el('span', { class: 'quiet' }, ` · ${charName(view.character)}`) : null),
    el('h3', {}, t('ui.name')),
    el('div', { class: 'row' }, name, el('button', {
      onclick: async () => { dialog.close(); await act('/api/names', { [player]: name.value }); },
    }, t('ui.save'))),
    el('h3', {}, t('ui.notes')),
    el('p', { class: 'quiet' }, t('ui.notes_help')),
    el('ul', { class: 'list' }, notes.map(n => el('li', { class: 'row' },
      el('span', { class: 'mark note' }, n.icon ? icon(n.icon) : null, n.label),
      el('button', {
        onclick: async () => { dialog.close(); await saveNotes(S.state.notes.filter(x => x.id !== n.id)); },
      }, t('ui.remove'))))),
    el('div', { class: 'row' }, iconPick, label, el('button', {
      onclick: async () => {
        if (!label.value.trim() && !iconPick.value) return;
        const note = { id: `n${Date.now()}`, player, icon: iconPick.value || null, label: label.value.trim() };
        dialog.close();
        await saveNotes([...(S.state.notes || []), note]);
      },
    }, t('ui.add_note'))),
    el('div', { class: 'actions' }, el('button', { onclick: () => dialog.close() }, t('ui.close'))));
  dialog.showModal();
}

/** The fields each override change takes (plan E3, D37), drawn as pickers. */
const CHANGE_FIELDS = {
  player: () => S.state.players.map(p => p.id),
  character: () => S.state.characters.map(c => c.id),
  thinks: () => S.state.characters.filter(c => c.team === 'townsfolk').map(c => c.id),
  alignment: () => ['Good', 'Evil'],
  life: () => ['Alive', 'Dead'],
  poisoned: () => [true, false],
  protected: () => [true, false],
};

const OVERRIDE_ORDER = ['SetCharacter', 'SetAlignment', 'SetLife', 'SetPoisoned', 'SetProtected', 'RecordRuling'];

/** Fields typed as free text (RecordRuling, GEN-ST-KEEP-RULING), not picked. */
const TEXT_FIELDS = { rule: 'input', question: 'textarea', ruling: 'textarea' };

/** The rule the engine is stopped on, if it is stopped citing one. */
function stoppedRule() {
  const report = (S.state && S.state.report) || {};
  if (report.status !== 'BLOCKED') return null;
  const cited = (report.diagnostics || []).find(d => d.rule);
  return cited ? cited.rule : null;
}

function openOverride() {
  const dialog = $('#override-dialog');
  const available = S.state.features.override;
  // The catalogue's order is lost on the way (a JSON object); list the changes in D37's order, the rest after.
  const rank = key => { const i = OVERRIDE_ORDER.indexOf(key); return i < 0 ? OVERRIDE_ORDER.length : i; };
  const changes = Object.entries(S.strings.overrides || {}).sort(([a], [b]) => rank(a) - rank(b) || a.localeCompare(b));
  let type = changes.length ? changes[0][0] : '';
  const values = {};
  // A ruling is recorded at the stop it answers: name that rule already.
  const stop = stoppedRule();
  if (stop) values.rule = stop;
  const reason = el('textarea', { 'aria-label': t('ui.override_reason'), required: true });
  const replaces = el('input', { type: 'text', placeholder: t('ui.override_replaces') });
  const draw = () => {
    const fields = (S.strings.overrides[type] || {}).fields || [];
    const typePick = el('select', { disabled: !available, onchange: e => { type = e.target.value; draw(); } });
    for (const [key] of changes) typePick.append(el('option', { value: key, selected: key === type }, t(`overrides.${key}`)));
    const pickers = fields.map(field => {
      if (TEXT_FIELDS[field]) {
        const box = el(TEXT_FIELDS[field], {
          type: TEXT_FIELDS[field] === 'input' ? 'text' : undefined,
          disabled: !available, 'aria-label': t(`fields.${field}`),
          oninput: e => { values[field] = e.target.value; },
        });
        box.value = values[field] || '';
        return el('label', { class: 'row' }, el('span', { class: 'eyebrow' }, t(`fields.${field}`)), box);
      }
      const pick = el('select', { disabled: !available, onchange: e => { values[field] = JSON.parse(e.target.value); } },
        el('option', { value: 'null' }, '—'));
      for (const v of (CHANGE_FIELDS[field] || (() => []))()) {
        pick.append(el('option', { value: JSON.stringify(v), selected: values[field] === v }, show(v, field)));
      }
      return el('label', { class: 'row' }, el('span', { class: 'eyebrow' }, t(`fields.${field}`)), pick);
    });
    dialog.replaceChildren(
      el('h2', {}, t('ui.override_title')),
      available ? el('p', { class: 'quiet' }, t('ui.override_help')) : el('p', { class: 'diag' }, t('ui.override_unavailable')),
      el('div', { class: 'row' }, typePick), ...pickers,
      el('h3', {}, t('ui.override_reason')), reason, replaces,
      el('div', { class: 'actions' },
        el('button', {
          class: 'primary', disabled: !available,
          onclick: async () => {
            if (!reason.value.trim()) { reason.focus(); return; }
            const change = { type };
            for (const field of fields) change[field] = values[field] === undefined ? null : values[field];
            dialog.close();
            await act('/api/override', {
              stateVersion: S.state.stateVersion, reason: reason.value.trim(),
              replaces: replaces.value.split(/[\s,]+/).filter(Boolean), change,
            });
          },
        }, t('ui.override_apply')),
        el('button', { onclick: () => dialog.close() }, t('ui.cancel'))));
  };
  draw();
  dialog.showModal();
}
