// Show to player: one full-screen message for the player in front of the
// Storyteller. It shows an instruction (what their ability asks them to
// choose) or what the engine has committed them to learn, and nothing else:
// never who they are, never what was not delivered, seats in seat order so
// that order reveals nothing.
'use strict';

/** What a player's choice asks of them, in the ability's own words (script-tool roles.json, zh-wiki 角色能力). */
const CHOOSE = {
  PoisonerChooses: 'display.choose_player',
  ImpChooses: 'display.choose_player',
  RavenkeeperChooses: 'display.choose_player',
  MonkChooses: 'display.choose_player_not_you',
  ButlerChooses: 'display.choose_player_not_you',
  FortuneTellerChooses: 'display.choose_two',
};

function showSeats(ids) {
  const players = [].concat(ids).map(playerById).filter(Boolean).sort((a, b) => a.seat - b.seat);
  return el('div', { class: 'show-seats' }, players.map(p => el('span', { class: 'show-seat' },
    t('ui.seat', { seat: p.seat }), S.state.names && S.state.names[p.id] ? el('small', {}, S.state.names[p.id]) : null)));
}

function showChars(ids) {
  return el('div', { class: 'show-chars' }, [].concat(ids).map(c => el('span', { class: 'show-char' }, icon(c), el('span', {}, charName(c)))));
}

const showBig = text => el('div', { class: 'show-big' }, text);
const showLine = text => el('div', { class: 'show-line' }, text);

/** The screen for information committed to `recipient`: headings (strings) and blocks, or null when there is nothing to show. */
function learnedScreen(ev, recipient) {
  switch (ev.type) {
    case 'ChefShown':
    case 'EmpathShown': return [t('display.learn'), showBig(String(ev.number))];
    case 'FortuneTellerShown': return [t('display.learn'), showBig(show(ev.result, 'result'))];
    case 'UndertakerShown':
    case 'RavenkeeperShown': return [t('display.learn'), showChars(ev.character)];
    case 'WasherwomanShown':
    case 'LibrarianShown':
    case 'InvestigatorShown': return [t('display.one_of'), showSeats([ev.shown.marked, ev.shown.wrong]), showChars(ev.shown.character)];
    case 'LibrarianShownZero': return [t('display.learn'), showLine(t('display.no_outsiders'))];
    case 'InvestigatorShownNoMinions': return [t('display.learn'), showLine(t('display.no_minions'))];
    case 'MinionInfoShown': {
      const others = (ev.minions || []).filter(m => m !== recipient);
      return [t('display.your_demon'), showSeats(ev.demon), ...(others.length ? [t('display.fellow_minions'), showSeats(others)] : [])];
    }
    case 'DemonInfoShown': return [t('display.your_minions'), showSeats(ev.minions), t('display.not_in_play'), showChars(ev.bluffs)];
    case 'NewImpShown': return [t('display.you_are'), showChars('imp')];
    case 'ScarletWomanShownDemon': return [t('display.you_are'), showChars(ev.demon)];
    case 'ChangeShown': return [t('display.you_are'), showChars(ev.character), showLine(show(ev.alignment, 'alignment'))];
    default: return null;
  }
}

/**
 * A confirmation that something was shown, read before it is confirmed: what the prompt says will be shown,
 * to whom, as [{ recipient, parts }]. The Storyteller shows it, then confirms.
 */
function promptScreens(prompt) {
  switch (prompt.type) {
    case 'ShowMinionInfo':
      return prompt.minions.map(m => ({ recipient: m, parts: learnedScreen({ type: 'MinionInfoShown', demon: prompt.demon, minions: prompt.minions }, m) }));
    case 'ShowScarletWomanDemon':
      return [{ recipient: prompt.player, parts: learnedScreen({ type: 'ScarletWomanShownDemon', demon: prompt.demon }, prompt.player) }];
    case 'ShowNewImp':
      return [{ recipient: prompt.player, parts: learnedScreen({ type: 'NewImpShown' }, prompt.player) }];
    case 'ShowChange':
      return [{ recipient: prompt.player, parts: learnedScreen({ type: 'ChangeShown', character: prompt.character, alignment: prompt.alignment }, prompt.player) }];
    default: return [];
  }
}

function openShow(parts) {
  const dialog = $('#show-dialog');
  dialog.replaceChildren(
    // A lone sentence is the whole message: large; otherwise sentences head the blocks they introduce.
    el('div', { class: 'show-body' }, parts.length === 1 && typeof parts[0] === 'string' ? showLine(parts[0])
      : parts.map(p => (typeof p === 'string' ? el('p', { class: 'show-head' }, p) : p))),
    el('p', { class: 'show-hint' }, t('display.close_hint')));
  dialog.onclick = () => dialog.close();
  dialog.onkeydown = e => { e.preventDefault(); dialog.close(); };
  dialog.showModal();
}

/** The card's Show buttons: what the asked player must do, and what the last act told someone. */
function showButtons(decision) {
  const buttons = [];
  const prompt = decision && decision.prompt;
  if (prompt && CHOOSE[prompt.type] && decision.owner && decision.owner.role === 'player') {
    const p = playerById(decision.owner.player);
    buttons.push(el('button', { class: 'show-btn', onclick: () => openShow([t(CHOOSE[prompt.type])]) },
      t('ui.show_choose', { seat: p ? p.seat : '?' })));
  }
  if (prompt && decision.kind === 'DeliveryConfirmation') {
    for (const { recipient, parts } of promptScreens(prompt)) {
      const p = playerById(recipient);
      if (p) buttons.push(el('button', { class: 'show-btn', onclick: () => openShow(parts) }, t('ui.show_learned', { seat: p.seat })));
    }
  }
  // Information the last act committed: each fresh event is the latest entry of what the view says was told.
  const told = (S.state.view && S.state.view.told) || [];
  for (const e of (S.state.report && S.state.report.events) || []) {
    const key = JSON.stringify(e.event || e);
    const entry = [...told].reverse().find(x => JSON.stringify(x.event) === key);
    const parts = entry && learnedScreen(entry.event, entry.recipient);
    const p = entry && playerById(entry.recipient);
    if (parts && p) buttons.push(el('button', { class: 'show-btn', onclick: () => openShow(parts) }, t('ui.show_learned', { seat: p.seat })));
  }
  return buttons.length ? el('div', { class: 'show-row' }, buttons) : null;
}
