// The exit run of the grimoire (stage UI): start `target/debug/grimoire` (cargo build -p clocktower-grimoire),
// then `node specs/designs/2026-12-14-grimoire-exit-run/run.js` with Playwright installed. Screenshots go to target/grimoire-run/final/.
// One whole Trouble Brewing game in one open page, by clicking.
const { chromium } = require('playwright');
const { execSync } = require('child_process');
const ROOT = require('path').resolve(__dirname, '../../..');
const OUT = `${ROOT}/target/grimoire-run/final/`;
require('fs').mkdirSync(OUT, { recursive: true });
let page, n = 0;
const log = (...a) => console.log(...a);
const wait = ms => page.waitForTimeout(ms);
async function shot(name) { await wait(1400); await page.screenshot({ path: `${OUT}${String(++n).padStart(2, '0')}-${name}.png` }); }
async function now() { return (await page.locator('#now').innerText()).replace(/\n+/g, ' | '); }
async function pending() { return page.evaluate(() => (S.state.pending[0] || {}).prompt); }
async function check(type) {
  const p = await pending();
  const st = await page.evaluate(() => S.state.report.status);
  if (!p || p.type !== type) throw new Error(`expected ${type}, got ${JSON.stringify(p)} status ${st}; NOW ${await now()}`);
  log('·', type);
}
const seat = async s => { await page.click(`.seat[data-player=p${s}] .token`); await wait(120); };
const btn = async text => { await page.locator('#now button', { hasText: text }).first().click(); await wait(250); };
const confirm = async () => { await page.locator('#now .alt .actions button.primary, #now .alt.solo .actions button.primary').first().click(); await wait(250); };
let S_LANG = 'en';
async function slayer(shooter, target) {
  await page.click('#now details.slayer summary');
  await page.click(`#now details.slayer .field:nth-of-type(1) button:nth-child(${shooter})`);
  await page.click(`#now details.slayer .field:nth-of-type(2) button:nth-child(${target})`);
  await page.click('#now details.slayer button.primary'); await wait(300);
}
async function lang(to) {
  await page.click('#tab-menu'); await page.click('#lang'); await page.click('#tab-menu'); S_LANG = to; await wait(200);
}
async function override(type, fields, reason) {
  await page.selectOption('#override-dialog select', type);
  const sels = page.locator('#override-dialog label.row select');
  for (let i = 0; i < fields.length; i++) await sels.nth(i).selectOption(fields[i]);
  await page.fill('#override-dialog textarea', reason);
}
/** Click the answer of this type in the current language. */
async function answer(type) {
  const label = await page.evaluate(ty => t(`answers.${ty}`), type);
  await page.locator('#now button', { hasText: label }).first().click(); await wait(300);
}
/** Answer each decision as a Storyteller might, by clicking, until `done()` says to stop. */
async function play(done) {
  for (let i = 0; i < 80; i++) {
    if (await done()) return;
    const { prompt, view } = await page.evaluate(() => ({ prompt: (S.state.pending[0] || {}).prompt, view: S.state.view }));
    if (!prompt) throw new Error(`nothing pending: ${await now()}`);
    log('·', prompt.type);
    const alive = view.players.filter(p => p.life === 'Alive');
    const n = id => Number(id.slice(1));
    switch (prompt.type) {
      case 'CloseEyes': await answer('EyesClosed'); break;
      case 'OpenNominations': await answer('OpenNominations'); break;
      case 'ShowScarletWomanDemon': await answer('ScarletWomanShownDemon'); break;
      case 'ShowNewImp': await answer('NewImpShown'); break;
      case 'ShowChange': await answer('ChangeShown'); break;
      case 'MonkChooses': await seat(n(prompt.options[0])); await confirm(); break;
      case 'ImpChooses': {
        const target = alive.find(p => p.alignment === 'Good' && prompt.options.includes(p.player));
        await seat(n(target.player)); await confirm(); break;
      }
      case 'ChooseNewImp': await seat(n(prompt.options[0])); await confirm(); break;
      case 'FortuneTellerChooses': await seat(n(prompt.options[0])); await seat(n(prompt.options[1])); await confirm(); break;
      case 'FortuneTellerLearns': await page.locator('#now .choices button').first().click(); await confirm(); break;
      case 'NominationsOpen': {
        const imp = alive.find(p => p.character === 'imp' && prompt.nominees.includes(p.player));
        const by = imp && prompt.nominators.find(x => x !== imp.player);
        if (by) { await seat(n(by)); await seat(n(imp.player)); await confirm(); } else await answer('CloseNominations');
        break;
      }
      case 'RecordVote': for (const p of alive) if (prompt.may_vote.includes(p.player)) await seat(n(p.player)); await confirm(); break;
      default: throw new Error(`no play for ${prompt.type}`);
    }
  }
  throw new Error('the game did not end');
}

(async () => {
  const browser = await chromium.launch();
  page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 });
  const errors = [];
  page.on('pageerror', e => errors.push(String(e)));
  await page.goto('http://127.0.0.1:7878/'); await wait(800);
  // Setup: 8 players, the characters drawn, the Drunk's belief.
  const chars = ['washerwoman', 'empath', 'fortuneteller', 'slayer', 'monk', 'drunk', 'scarletwoman', 'imp'];
  await page.selectOption('#setup .row select', '8');
  for (let i = 0; i < 8; i++) await page.selectOption(`#setup .seats-setup label:nth-child(${i + 1}) select`, chars[i]);
  await page.selectOption('#setup .seats-setup label:nth-child(6) select:nth-of-type(2)', 'chef');
  await shot('setup');
  await page.click('#setup .actions button.primary'); await wait(400);
  await check('ChooseRedHerring'); await seat(1); await confirm();
  await check('CloseEyes'); await btn('Eyes closed');
  await check('ShowMinionInfo'); await shot('minion-info');
  await btn('Show Player 7'); await shot('show-minion-info'); await page.keyboard.press('Space'); await wait(200);
  await btn('Shown');
  await check('ShowDemonInfo'); for (const c of ['Mayor', 'Soldier', 'Virgin']) await btn(c); await confirm();
  await check('WasherwomanLearns'); await btn('Player 2'); await btn('Empath');
  await page.locator('#now .field').nth(2).locator('button', { hasText: 'Player 7' }).click(); await shot('washerwoman'); await confirm();
  await check('ChefLearns'); await btn('0'); await confirm();
  await check('EmpathLearns'); await btn('0'); await confirm();
  await check('FortuneTellerChooses'); await seat(8); await seat(1); await shot('ft-choose'); await confirm();
  await check('FortuneTellerLearns'); await btn('Yes'); await confirm();
  await check('OpenNominations'); await shot('day1'); await btn('Show Player 3'); await shot('show-ft'); await page.keyboard.press('Space'); await wait(200);
  await btn('Open nominations');
  await check('NominationsOpen'); await seat(1); await seat(6); await confirm();
  await check('RecordVote'); await seat(1); await seat(2); await seat(3); await confirm();
  await check('NominationsOpen'); await btn('Close nominations');
  await check('CloseEyes'); await btn('Eyes closed');
  await check('MonkChooses'); await seat(3); await confirm();
  // Restart the grimoire with this page left open, then go on clicking.
  execSync('pkill -x grimoire; sleep 1; (target/debug/grimoire > target/grimoire-run/server.log 2>&1 &); sleep 1', { cwd: ROOT, shell: '/bin/sh' });
  log('· grimoire restarted');
  await check('ImpChooses'); await seat(2); await confirm();
  await shot('reloaded-after-restart');
  await check('ImpChooses'); await seat(2); await confirm();
  await check('FortuneTellerChooses'); await seat(4); await seat(5); await confirm();
  await check('FortuneTellerLearns'); await btn('No'); await confirm();
  await check('OpenNominations'); await btn('Open nominations');
  await check('NominationsOpen'); await seat(3); await seat(1); await confirm();
  await check('RecordVote'); await seat(3); await seat(5); await seat(6); await confirm();
  await check('NominationsOpen');
  // The Slayer kills the Imp; the Scarlet Woman becomes the Imp; 6 alive now: the engine stops.
  // The Slayer kills the Imp after that vote; the Scarlet Woman becomes the Imp and 6 are alive. The vote was
  // judged at its tally (D-rule-threshold-counted-at-tally), so the day goes on: no stop.
  await slayer(4, 8);
  await check('NominationsOpen'); await shot('mid-day-death-no-stop');
  // No stop is reachable in this game's normal play, so the Storyteller forces one: an override makes the Drunk
  // a second Imp, which the engine cannot run at night (TB-IMP-CHOICE).
  await page.click('#tab-menu'); await page.click('#override');
  await override('SetCharacter', ['"p6"', '"imp"'], 'Exit run: force a gap, a second Imp at night');
  await shot('override-dialog');
  await page.click('#override-dialog button.primary'); await wait(400);
  await page.click('#tab-menu'); // close the menu again
  // An override that changes a character asks for the player to be shown it (GEN-ALIGN-LEARNS-CHANGE).
  await check('ShowChange'); await btn('Show Player 6'); await shot('show-change'); await page.keyboard.press('Space'); await wait(200);
  await answer('ChangeShown');
  log('· forced', JSON.stringify(await page.evaluate(() => [S.state.report.accepted, (S.state.report.events || []).map(e => e.event.type).join(',')])));
  // Go back: a nomination recorded by mistake is undone.
  await check('NominationsOpen'); await seat(5); await seat(3); await confirm();
  await check('RecordVote');
  await page.click('#tab-menu'); await page.click('#back'); await wait(200); await shot('go-back-dialog');
  await page.locator('#back-dialog li button').filter({ hasText: 'Day 2: nominations are open' }).first().click(); await wait(400);
  await page.click('#tab-menu'); // close the menu again
  await check('NominationsOpen'); await shot('after-go-back');
  await answer('CloseNominations');
  await play(() => page.evaluate(() => S.state.report.status === 'BLOCKED'));
  log('· stopped', JSON.stringify(await page.evaluate(() => S.state.report.diagnostics)));
  await shot('engine-stopped');
  await lang('zh'); await shot('engine-stopped-zh'); await lang('en');
  // Past the gap: the Storyteller rules that one Imp acts tonight, the one who already chose, and the other
  // goes back to what they were.
  const back = await page.evaluate(() => {
    const attack = [...S.state.log].reverse().find(e => e.kind === 'event' && e.event.type === 'ImpAttacked');
    const other = S.state.view.players.find(p => p.character === 'imp' && p.life === 'Alive' && p.player !== attack.event.imp);
    return other.player === 'p6' ? ['"p6"', '"drunk"', '"chef"'] : [`"${other.player}"`, '"scarletwoman"'];
  });
  await page.click('#now .banner.stop button.primary'); await wait(200);
  await override('SetCharacter', back, 'Ruling: one Imp acts tonight; the other is what they were before');
  await page.click('#override-dialog button.primary'); await wait(400);
  const after = await page.evaluate(() => [S.state.report.status, S.state.report.accepted, (S.state.report.events || []).map(e => e.event.type).join(',')]);
  log('· after override', JSON.stringify(after));
  if (after[0] === 'BLOCKED') throw new Error('still stopped after the override');
  await shot('after-override');
  // On to a win, by the same clicks; Chinese from the next day.
  let switched = false;
  await play(async () => {
    const st = await page.evaluate(() => [S.state.report.status, (S.state.pending[0] || {}).prompt]);
    if (!switched && st[1] && st[1].type === 'OpenNominations') { await lang('zh'); await shot('day-zh'); switched = true; }
    return st[0] === 'TERMINAL' || (st[1] && st[1].type === 'AnnounceWin');
  });
  await check('AnnounceWin'); await shot('announce-win-zh'); await answer('WinAnnounced');
  const end = await page.evaluate(() => [S.state.report.status, JSON.stringify(S.state.report.outcome)]);
  log('· end', end); await shot('good-wins-zh');
  await page.click('#tab-log'); await shot('log-zh');
  await lang('en'); await shot('log-en'); await page.click('#tab-log'); await shot('good-wins-en');
  // The same board on a phone in portrait.
  await page.click('#tab-log');
  await page.setViewportSize({ width: 390, height: 844 }); await wait(400);
  await page.screenshot({ path: `${OUT}${String(++n).padStart(2, '0')}-phone.png`, fullPage: true });
  log('page errors', errors);
  await browser.close();
})().catch(async e => { console.error('FAILED', e.message); if (page) await page.screenshot({ path: OUT + 'failure.png' }); process.exit(1); });
