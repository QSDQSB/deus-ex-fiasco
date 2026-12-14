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
const confirm = () => btn(S_LANG === 'zh' ? '确认' : 'Confirm');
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
  await slayer(4, 8);
  const status = await page.evaluate(() => S.state.report.status);
  log('· status', status); if (status !== 'BLOCKED') throw new Error('expected a stop');
  await shot('engine-stopped');
  await lang('zh'); await shot('engine-stopped-zh'); await lang('en');
  // Override from the stop: the Storyteller's ruling is that Player 1 is executed by the earlier vote.
  await page.click('#now .banner.stop button.primary'); await wait(200);
  await override('SetLife', ['"p1"', '"Dead"'], 'Ruling: the earlier vote now puts Player 1 to death');
  await shot('override-dialog');
  await page.click('#override-dialog button.primary'); await wait(400);
  const after = await page.evaluate(() => [S.state.report.status, S.state.report.accepted, (S.state.report.events || []).map(e => e.event.type).join(',')]);
  log('· after override', JSON.stringify(after));
  await shot('after-override');
  // Go back to before the Slayer's shot and play on without it.
  await page.click('#now .banner.stop button:not(.primary)'); await wait(200);
  await shot('go-back-dialog');
  await page.locator('#back-dialog li button').filter({ hasText: 'Day 2: nominations are open' }).first().click(); await wait(400);
  await check('NominationsOpen'); await shot('after-go-back');
  await seat(4); await seat(8); await confirm();
  await check('RecordVote'); for (const s of [1, 4, 5, 6]) await seat(s); await confirm();
  await check('NominationsOpen'); await shot('on-the-block'); await btn('Close nominations');
  await check('CloseEyes'); await btn('Eyes closed');
  await check('MonkChooses'); await seat(4); await confirm();
  await check('ShowScarletWomanDemon'); await btn('Show Player 7'); await shot('show-you-are-the-imp'); await page.keyboard.press('Space'); await wait(200);
  await btn('Shown');
  await check('ImpChooses'); await seat(6); await confirm();
  await check('FortuneTellerChooses'); await seat(7); await seat(5); await confirm();
  await check('FortuneTellerLearns'); await btn('Yes'); await confirm();
  await check('OpenNominations');
  await lang('zh'); await shot('day3-zh');
  await btn('开放提名');
  await check('NominationsOpen'); await seat(1); await seat(7); await confirm();
  await check('RecordVote'); for (const s of [1, 3, 4, 5]) await seat(s); await confirm();
  await check('NominationsOpen'); await btn('结束提名');
  await check('AnnounceWin'); await shot('announce-win-zh'); await btn('已宣布');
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
