#!/usr/bin/env python3
"""Storyteller helper over the grimoire API (http://127.0.0.1:7878), for simulated games (tools/simulation/README.md).
Run with SIM_DIR set to the run directory holding setup.json.
  st.py new                 start the game from setup.json, write each player's file
  st.py status              phase, alive, pending decisions (with ids), recent events
  st.py answer ID 'JSON'    answer pending decision ID with the answer JSON
  st.py override 'JSON'     POST /api/override (stateVersion filled in)
  st.py branch SEQ          go back to log seq SEQ
  st.py grimoire            the true grimoire (Storyteller only)
  st.py say P 'TEXT'        player P says TEXT publicly (appended to the public record)
  st.py public              the public record (players may read)
  st.py me P                player P's own private file (only P may read)
  st.py spyfake 'TEXT'      before answering ShowSpyGrimoire with False: the false Grimoire the Spy is shown
  st.py deliver            what each player newly learnt since the last delivery (point-in-time), as JSON
  st.py sync                rewrite players/pN.md and public.md from the engine
The deterministic driver (each prints one JSON object; JSON arguments may be '-' to read stdin):
  st.py asks                answer clerical steps, deliver, then list who is woken tonight to choose (asks in Chinese)
  st.py night CHOICES       run the night with the players' choices {"3": [7], "9": [1, 2]}; stops at
                            {status: decide|reask|day|over|stopped}
  st.py day INTENTS         resolve the day from the players' intents (README); stops at {status: night|decide|tally|over|stopped}
  st.py minutes             the public minutes of every day so far, engine boilerplate dropped
  st.py deal SEED           write a random legal 12-player setup.json from SEED (the same seed, the same setup)
  st.py selftest            check the vote resolution, the table and deal (no server needed)
"""
import json, os, random, re, sys, urllib.request

def resolve_voters(nominee, may_vote, alive, intents):
    """Who raises a hand on `nominee` (a seat number), from the intents keyed by seat number:
    a living player votes if the nominee is in voteFor, and with onlyIfVotes P only if P votes too
    (least fixed point, so a cycle of conditions raises no hand); a dead player votes only on deadVoteOn.
    Only players in the engine's may_vote are considered."""
    sure, cond = set(), {}
    for v in may_vote:
        it = intents.get(v[1:]) or {}
        if v not in alive:
            if it.get("deadVoteOn") == nominee: sure.add(v)
        elif nominee in (it.get("voteFor") or []):
            if it.get("onlyIfVotes"): cond[v] = f"p{it['onlyIfVotes']}"
            else: sure.add(v)
    votes, grew = set(sure), True
    while grew:
        grew = False
        for v, p in cond.items():
            if v not in votes and p in votes: votes.add(v); grew = True
    return sorted(votes, key=lambda p: int(p[1:]))

def table(s):
    """The public state of the table, from announcements only: who is alive, who is dead, whose dead vote is spent."""
    dead, spent = set(), set()
    for e in s["log"]:
        if e["kind"] != "event": continue
        ev = e["event"]
        if ev["type"] == "DeathAnnounced" or (ev["type"] == "ExecutionAnnounced" and ev.get("died")): dead.add(int(ev["player"][1:]))
        if ev["type"] == "VoteTokenRemoved": spent.add(int(ev["player"][1:]))
    return {"alive": [p["seat"] for p in s["players"] if p["seat"] not in dead], "dead": sorted(dead), "deadVoteSpent": sorted(spent & dead)}

TB = {"townsfolk": ["washerwoman", "librarian", "investigator", "chef", "empath", "fortuneteller", "undertaker", "monk",
                    "ravenkeeper", "virgin", "slayer", "soldier", "mayor"],
      "outsider": ["butler", "drunk", "recluse", "saint"], "minion": ["poisoner", "spy", "scarletwoman", "baron"], "demon": ["imp"]}
def deal(seed):
    """A 12-player setup: 7 Townsfolk, 2 Outsiders, 2 Minions, the Imp; the Baron trades 2 Townsfolk for 2 Outsiders.
    The Drunk thinks they are a Townsfolk that is not in play (D56). Deterministic in seed."""
    rng = random.Random(seed)
    minions = rng.sample(TB["minion"], 2)
    tf, out = (5, 4) if "baron" in minions else (7, 2)
    town, outs = rng.sample(TB["townsfolk"], tf), rng.sample(TB["outsider"], out)
    chars = town + outs + minions + TB["demon"]; rng.shuffle(chars)
    setup = {"characters": {f"p{i + 1}": c for i, c in enumerate(chars)}}
    if "drunk" in outs:
        setup["drunk"] = [{"player": f"p{chars.index('drunk') + 1}", "townsfolk": rng.choice([t for t in TB["townsfolk"] if t not in town])}]
    return setup

if sys.argv[1:2] == ["selftest"]:
    I = {"1": {"voteFor": [5]}, "2": {"voteFor": [5], "onlyIfVotes": 3}, "3": {"voteFor": [5], "onlyIfVotes": 1},
         "4": {"voteFor": [5], "onlyIfVotes": 6}, "6": {"voteFor": [5], "onlyIfVotes": 4},
         "7": {"deadVoteOn": 5}, "8": {"deadVoteOn": 9, "voteFor": [5]}, "9": {"voteFor": [5]}}
    alive = {"p1", "p2", "p3", "p4", "p6", "p9"}
    may = ["p1", "p2", "p3", "p4", "p6", "p7", "p8"]  # p9 may not vote
    assert resolve_voters(5, may, alive, I) == ["p1", "p2", "p3", "p7"], resolve_voters(5, may, alive, I)
    assert resolve_voters(9, may, alive, I) == ["p8"]
    assert resolve_voters(5, may, alive, dict(I, **{"1": {}})) == ["p7"]  # the chain 2 <- 3 <- 1 falls with 1
    ev = lambda **e: {"kind": "event", "event": e}
    S = {"players": [{"seat": n} for n in (1, 2, 3)], "log": [ev(type="DeathAnnounced", player="p2"), ev(type="ExecutionAnnounced", player="p3", died=False),
         ev(type="VoteTokenRemoved", player="p2"), ev(type="VoteTokenRemoved", player="p1")]}
    assert table(S) == {"alive": [1, 3], "dead": [2], "deadVoteSpent": [2]}, table(S)  # p3 survived; p1's removal is not a dead vote
    for seed in range(200):
        su = deal(seed); c = list(su["characters"].values()); kind = {x: k for k, xs in TB.items() for x in xs}
        n = {k: sum(kind[x] == k for x in c) for k in TB}
        assert len(c) == 12 and len(set(c)) == 12 and n["minion"] == 2 and n["demon"] == 1, su
        assert (n["townsfolk"], n["outsider"]) == ((5, 4) if "baron" in c else (7, 2)), su
        assert ("drunk" in c) == ("drunk" in su) and all(d["townsfolk"] not in c for d in su.get("drunk", [])), su
    assert deal(7) == deal(7)
    print("ok"); sys.exit(0)
if sys.argv[1:2] == ["deal"]:  # no server needed
    su = deal(int(sys.argv[2])); json.dump(su, open(f"{os.environ['SIM_DIR']}/setup.json", "w")); print(json.dumps(su)); sys.exit(0)

# The run directory (setup.json, delivered.json, requests.log) is $SIM_DIR, never the repository.
D = os.environ["SIM_DIR"]; API = "http://127.0.0.1:7878"
def call(method, path, body=None):
    req = urllib.request.Request(API + path, method=method, data=None if body is None else json.dumps(body).encode(),
                                 headers={"Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(req) as r: code, out = r.status, json.load(r)
    except urllib.error.HTTPError as e:
        code, out = e.code, json.loads(e.read() or b"{}")
    with open(f"{D}/requests.log", "a") as f: f.write(json.dumps({"method": method, "path": path, "body": body, "status": code}, ensure_ascii=False) + "\n")
    return code, out
S = call("GET", "/api/strings")[1]
def st():
    s = call("GET", "/api/state")[1]
    # The grimoire has one current game for every client, so another page can load an old
    # game over this run's; stop rather than play on in the wrong game.
    mine = f"{D}/game.txt"
    if os.path.exists(mine) and s.get("game") != open(mine).read().strip():
        print(json.dumps({"status": "stopped", "diagnostics": f"the grimoire is showing {s.get('game')}, not this run's game {open(mine).read().strip()}: another page or client loaded it"}, ensure_ascii=False)); sys.exit(0)
    return s
def names(s): return {c["id"]: c["zh"] for c in s["characters"]}
def fmt(v, cz, field=None):
    V = S.get("values", {})
    if isinstance(v, bool):
        named = V.get(field, {}).get("true" if v else "false") if field else None
        return named["zh"] if named else ("是" if v else "否")
    if isinstance(v, str):
        if re.fullmatch(r"p\d+", v): return v[1:] + "号"
        if v in cz: return cz[v]
        return V[v]["zh"] if isinstance(V.get(v), dict) and "zh" in V[v] else v
    if isinstance(v, list): return "、".join(fmt(x, cz) for x in v) or "无"
    if isinstance(v, dict):
        if "players" in v and isinstance(v["players"], list):  # spy's grimoire
            return "；".join(f"{fmt(p.get('player'),cz)}{fmt(p.get('character'),cz)}" + (f"（以为是{fmt(p['thinks'],cz)}）" if p.get("thinks") else "")
                            + ("（死亡）" if p.get("life") == "Dead" else "") for p in v["players"])
        return json.dumps(v, ensure_ascii=False)
    return str(v)
def render(ev, cz):
    t = S["events"].get(ev["type"])
    if not t: return ev["type"] + " " + json.dumps(ev, ensure_ascii=False)
    def get(path):
        x = ev
        for k in path.split("."): x = x.get(k) if isinstance(x, dict) else None
        return fmt(x, cz, path.split(".")[-1]) if x is not None else "—"
    return re.sub(r"\{([\w.]+)\}", lambda m: get(m.group(1)), t["zh"])
# Reminder tokens an information character's ability leaves in the Grimoire: (whose token, marked token, wrong token).
TOKENS = {"WasherwomanShown": ("washerwoman", "镇民", "错误"), "LibrarianShown": ("librarian", "外来者", "错误"),
          "InvestigatorShown": ("investigator", "爪牙", "错误")}
def grimoire_text(s, cz, for_player=False):
    """The whole Grimoire as it stands. for_player: what a Spy who looks sees (TB-SPY-SEES-GRIMOIRE), only character and
    reminder tokens; otherwise also tonight's choices so far, which are the Storyteller's record, not tokens."""
    stz = S.get("statuses", {}); marks = {}
    for t in s["view"].get("told", []):
        ev = t["event"]; tok = TOKENS.get(ev.get("type"))
        if tok and isinstance(ev.get("shown"), dict):
            for k, label in (("marked", tok[1]), ("wrong", tok[2])):
                marks.setdefault(ev["shown"][k], []).append(f"{cz.get(tok[0], tok[0])}提示：{label}")
    lines = []
    for p in s["view"]["players"]:
        bits = [f"{p['player'][1:]}号：{cz.get(p['character'], p['character'])}（{fmt(p['alignment'], cz)}，{fmt(p['life'], cz)}）"]
        if p.get("thinks"): bits.append(f"以为自己是{cz.get(p['thinks'], p['thinks'])}")
        for x in p.get("statuses", []):
            name = stz.get(x["kind"], {}).get("zh", x["kind"])
            bits.append(name + (f"（来自{x['by'][1:]}号{cz.get(x.get('character'), '')}）" if x.get("by") else ""))
        bits += marks.get(p["player"], [])
        lines.append("，".join(bits))
    bluffs = [e["event"]["bluffs"] for e in s["log"] if e["kind"] == "event" and e["event"].get("type") == "DemonInfoShown"]
    if bluffs: lines.append("恶魔的伪装角色：" + fmt(bluffs[-1], cz))
    if for_player: return "\n".join(lines)
    tonight, seen = [], False
    for e in s["log"]:
        if e["kind"] != "event": continue
        ev = e["event"]
        if ev["type"] == "Dusk": tonight, seen = [], True
        elif ev["type"] == "Dawn": tonight, seen = [], False
        elif seen and ev["type"] in ("PoisonerChose", "MonkChose", "ImpAttacked", "ButlerChose", "FortuneTellerChose", "RavenkeeperChose", "Died", "MayorDeathRedirected"):
            tonight.append(render(ev, cz))
    if tonight: lines.append("今晚到目前为止：" + "；".join(tonight))
    return "\n".join(lines)
def phase_zh(p): return {"Setup": "开局", "Night": f"第{p.get('number')}夜", "Day": f"第{p.get('number')}天"}[p["kind"]]
def sync(s=None, only=None):
    s = s or st(); cz = names(s); setup = json.load(open(f"{D}/setup.json"))
    says = [json.loads(l) for l in open(f"{D}/says.jsonl")] if os.path.exists(f"{D}/says.jsonl") else []
    pub, phase = [], "开局"
    for e in s["log"]:
        if e["kind"] == "event":
            ev = e["event"]; t = S["events"].get(ev["type"], {})
            if ev["type"] == "Dusk": phase = f"第{ev['night']}夜"
            if ev["type"] == "Dawn": phase = f"第{ev['night']}天"
            if t.get("channel") == "public": pub.append((e["seq"], f"[{phase}] {render(ev, cz)}"))
    for x in says: pub.append((x["seq"] + 0.5, f"[{x['phase']}] {x['player'][1:]}号说：{x['text']}"))
    pub.sort(key=lambda x: x[0])
    pubtext = "# 公开记录（全桌都看到或听到的）\n\n" + "\n".join(l for _, l in pub) + "\n"
    if only == "public": return pubtext
    if only is None: open(f"{D}/public.md", "w").write(pubtext); os.makedirs(f"{D}/players", exist_ok=True)
    told = {}
    for t in s["view"].get("told", []):
        told.setdefault(t["recipient"], []).append(f"[{phase_zh(t['phase'])}] {render(t['event'], cz)}")
    for p in s["players"]:
        pid = p["id"]; ch = setup["characters"][pid]
        shown = next((d["townsfolk"] for d in setup.get("drunk", []) if d["player"] == pid), ch)
        ab = next(c["ability_zh"] for c in s["characters"] if c["id"] == shown)
        team = "邪恶" if shown in ("imp", "spy", "poisoner", "scarletwoman", "baron") else "善良"
        body = [f"# 你是{pid[1:]}号玩家（只读这个文件和 public.md）", "", f"开局时说书人告诉你：你的角色是**{cz[shown]}**，{team}阵营。", f"能力：{ab}", "",
                "## 说书人私下告诉你的信息（按时间）"] + (told.get(pid) or ["（暂无）"])
        if only == pid: return "\n".join(body) + "\n"
        if only is None: open(f"{D}/players/{pid}.md", "w").write("\n".join(body) + "\n")
def status(s=None):
    s = s or st(); cz = names(s); v = s["view"]
    print(f"阶段 {phase_zh(v['phase'])} · 存活 {v['alive']} · 处决需 {v['votes_needed']} 票 · 待处决 {v['block']} · stateVersion {s['stateVersion']} · outcome {s['report'].get('outcome')} · status {s['report'].get('status')}")
    for d in s["report"].get("diagnostics", []): print("诊断:", json.dumps(d, ensure_ascii=False))
    for e in s["report"].get("events", []): print(f"  事件 #{e['seq']} {render(e['event'], cz)}  {e.get('rules')}")
    print("待决：")
    for d in s["pending"]: print("  id", d["id"], d["kind"], d.get("rule"), json.dumps(d["prompt"], ensure_ascii=False))
def post(path, body):
    code, out = call("POST", path, body)
    if code != 200: print("HTTP", code, json.dumps(out, ensure_ascii=False)[:1500])
    s = st(); sync(s); status(s)
def deliver():
    """What each player has newly seen or been told since the last delivery, point-in-time; marks it delivered."""
    s = st(); cz = names(s); setup = json.load(open(f"{D}/setup.json")); path = f"{D}/delivered.json"
    done = json.load(open(path)) if os.path.exists(path) else {"public": 0, "told": {}, "intro": False}
    pub = []
    phase = "开局"
    for e in s["log"]:
        if e["kind"] == "event":
            ev = e["event"]; t = S["events"].get(ev["type"], {})
            if ev["type"] == "Dusk": phase = f"第{ev['night']}夜"
            if ev["type"] == "Dawn": phase = f"第{ev['night']}天"
            if t.get("channel") == "public": pub.append(f"[{phase}] {render(ev, cz)}")
    out = {"public": pub[done["public"]:], "private": {}}
    told = {}; snaps = json.load(open(f"{D}/spy_snapshots.json")) if os.path.exists(f"{D}/spy_snapshots.json") else []; k = 0
    for t in s["view"].get("told", []):
        line = f"[{phase_zh(t['phase'])}] {render(t['event'], cz)}"
        if t["event"].get("type") == "SpyShownGrimoire":
            line += "：\n" + (snaps[k] if k < len(snaps) else "（快照缺失）"); k += 1
        told.setdefault(t["recipient"], []).append(line)
    for p in s["players"]:
        pid = p["id"]; n = pid[1:]; new = []
        if not done["intro"]:
            ch = setup["characters"][pid]; shown = next((d["townsfolk"] for d in setup.get("drunk", []) if d["player"] == pid), ch)
            ab = next(c["ability_zh"] for c in s["characters"] if c["id"] == shown)
            team = "邪恶" if shown in ("imp", "spy", "poisoner", "scarletwoman", "baron") else "善良"
            new.append(f"[开局] 说书人告诉你：你是{n}号，角色是{cz[shown]}（{team}阵营）。能力：{ab}")
        mine = told.get(pid, []); new += mine[done["told"].get(pid, 0):]; done["told"][pid] = len(mine)
        if new: out["private"][n] = new
    done["public"] = len(pub); done["intro"] = True
    json.dump(done, open(path, "w")); return out

# ---- The deterministic driver (asks, night, day, minutes): clerical steps are answered here, judgement is left to the Storyteller.
# Confirmations with nothing to choose. Any other DeliveryConfirmation stops as a decision rather than be guessed.
CLERICAL = {"CloseEyes": "EyesClosed", "ShowMinionInfo": "MinionInfoShown", "UndertakerShowNothing": "UndertakerShownNothing",
            "ShowNewImp": "NewImpShown", "ShowScarletWomanDemon": "ScarletWomanShownDemon", "AnnounceWin": "WinAnnounced",
            "ShowChange": "ChangeShown"}
# A player's own night choice: prompt type -> (field naming the player, answer type).
CHOOSER = {"PoisonerChooses": ("poisoner", "PoisonerChose"), "MonkChooses": ("monk", "MonkChose"),
           "ImpChooses": ("imp", "ImpAttacked"), "ButlerChooses": ("butler", "ButlerChose"),
           "FortuneTellerChooses": ("fortune_teller", "FortuneTellerChose"), "RavenkeeperChooses": ("ravenkeeper", "RavenkeeperChose")}
# Answer shapes of the Storyteller's decisions (crates/rulesets/src/tb/vocabulary/), so the Storyteller need not look them up.
ANSWERS = {
    "ShowDemonInfo": '{"type":"DemonInfoShown","bluffs":[3 character ids from options]}',
    "ChooseRedHerring": '{"type":"RedHerringChosen","player":"pN"}',
    "ChefToldBeforehand": '{"type":"ChefToldBeforehand","told":true|false}',
    "ChefLearns": '{"type":"ChefShown","number":N}',
    "EmpathLearns": '{"type":"EmpathShown","number":N}',
    "FortuneTellerLearns": '{"type":"FortuneTellerShown","result":one of options}',
    "InvestigatorLearns": '{"type":"InvestigatorShown","shown":TWO} or {"type":"InvestigatorShownNoMinions"}',
    "LibrarianLearns": '{"type":"LibrarianShown","shown":TWO} or {"type":"LibrarianShownZero"}',
    "WasherwomanLearns": '{"type":"WasherwomanShown","shown":TWO}',
    "UndertakerLearns": '{"type":"UndertakerShown","character":one of options}',
    "RavenkeeperLearns": '{"type":"RavenkeeperShown","character":one of options}',
    "ShowSpyGrimoire": '{"type":"SpyShownGrimoire","shown":"True"} (the true Grimoire; a string, not a boolean) or {"type":"SpyShownGrimoire","shown":"False"} (first run st.py spyfake \'TEXT\')',
    "SpyMinionRegistration": '{"type":"SpyRegisteredMinion","registered":one of options}',
    "SpyAlignmentRegistration": '{"type":"SpyRegisteredAlignment","alignment":one of options}',
    "SpyCharacterRegistration": '{"type":"SpyRegisteredCharacter","character":one of options}',
    "RecluseAlignmentRegistration": '{"type":"RecluseRegisteredAlignment","alignment":one of options}',
    "RecluseCharacterRegistration": '{"type":"RecluseRegisteredCharacter","character":one of options}',
    "MayorWouldDie": '{"type":"MayorDies"} or {"type":"SubstituteDies","player":one of options}',
    "ChooseNewImp": '{"type":"NewImpChosen","player":one of options}',
    "ChooseDeathTriggerTiming": '{"type":"DeathTriggerTimingChosen","timing":"AtOnce"|"AtNightOrderPlace"}',
    "OrderInformationAbilities": '{"type":"InformationAbilitiesOrdered","order":every player of players, each once, first to act first}',
    "PendingAtWin": '{"type":"ResolvePendingFirst"} or {"type":"EndNow"}',
}
ANSWERS = {k: v.replace("TWO", '{"marked":an option\'s marked,"wrong":any other player,"character":one of that option\'s characters}')
           for k, v in ANSWERS.items()}
ASK = {"poisoner": "请选择一名玩家：他今晚和明天白天中毒。", "monk": "请选择一名除你以外的玩家：他今晚不会被恶魔杀死。",
       "imp": "请选择一名玩家：他今晚死亡（你也可以选择自己）。", "butler": "请选择一名除你以外的玩家作为你的主人：明天你只能在主人投票时投票。",
       "fortuneteller": "请选择两名玩家：我会告诉你他们之中是否有恶魔。",
       "ravenkeeper": "如果你今晚死亡，你会被唤醒并选择一名玩家，得知他的角色。现在先告诉我：如果你今晚死亡，你选择谁？"}
NOT_NIGHT_1 = {"monk", "imp", "ravenkeeper"}
MINUTES = {"DeathAnnounced", "ExecutionAnnounced", "NobodyDiedAnnounced", "Nominated", "VoteTallied", "AboutToDie",
           "NoLongerAboutToDie", "NominatorExecutedByVirgin", "SlayerChose", "SlayerClaimWithoutAbility", "NothingHappened", "WinAnnounced"}

def emit(x): print(json.dumps(x, ensure_ascii=False)); sys.exit(0)
def arg_json(x): return json.load(sys.stdin) if x == "-" else json.loads(x)
def pending(s): return s["pending"][0] if s["pending"] else None
def submit(s, d, answer):
    """Answer decision d: None if the engine accepted it, else its diagnostics."""
    code, r = call("POST", "/api/answer", {"decision": d["id"], "stateVersion": s["stateVersion"], "answer": answer})
    rep = r.get("report") or {}
    return None if code == 200 and rep.get("accepted") else (rep.get("diagnostics") or [r])
def tpl(text, obj, cz):
    def get(path):
        x = obj
        for k in path.split("."): x = x.get(k) if isinstance(x, dict) else None
        return fmt(x, cz, path.split(".")[-1]) if x is not None else "—"
    return re.sub(r"\{([\w.]+)\}", lambda m: get(m.group(1)), text)
def decide(s, d):
    cz = names(s); p = d["prompt"]
    emit({"status": "decide", "decision": {"id": d["id"], "kind": d["kind"], "rule": d.get("rule"),
          "text": tpl(S["prompts"].get(p["type"], {}).get("zh", p["type"]), p, cz)},
          "prompt": {k: x for k, x in p.items() if k != "options"}, "options": p.get("options"), "answer": ANSWERS.get(p["type"], "see crates/rulesets/src/tb/vocabulary/"),
          "grimoire": grimoire_text(s, cz)})
def stop(s, why=None, d=None):
    """No decision left: the game is over, or the engine stopped (or refused a clerical answer)."""
    rep = s["report"]
    if rep.get("outcome") and not why: emit({"status": "over", "winner": rep["outcome"]})
    emit({"status": "stopped", "engine_status": rep.get("status"), "decision": d, "diagnostics": why or rep.get("diagnostics")})
def clerical(s, d):
    """Answer d if it is a clerical step; True if it was."""
    t = d["prompt"]["type"]
    if d["kind"] in ("PhaseControl", "DeliveryConfirmation") and t in CLERICAL:
        why = submit(s, d, {"type": CLERICAL[t]})
        if why: stop(s, why, d)
        return True
    return False
def thinks(p): return p.get("thinks") or p["character"]
def asks():
    """Answer clerical steps up to the first decision that is not clerical, deliver, and list tonight's asks."""
    while True:
        s = st(); d = pending(s)
        if d is None or d["prompt"]["type"] in ("AnnounceWin", "OpenNominations") or not clerical(s, d): break
    # A Storyteller decision in Setup (the Red Herring) comes before night 1: night 1's Storyteller call answers it.
    v = s["view"]; ph = v["phase"]; night = ph.get("number") if ph["kind"] == "Night" else 1 if ph["kind"] == "Setup" else None
    ask = [] if night is None else [{"player": int(p["player"][1:]), "as": thinks(p), "ask": ASK[thinks(p)]}
           for p in v["players"] if p["life"] == "Alive" and thinks(p) in ASK and not (night == 1 and thinks(p) in NOT_NIGHT_1)]
    return {"night": night, "asks": ask, "delivery": deliver(), "table": table(s)}
def minutes(s=None):
    """Each day's public minutes with engine boilerplate dropped, {day: [lines]}; the night's deaths open the day."""
    s = s or st(); cz = names(s); days, day = {}, 0
    for e in s["log"]:
        if e["kind"] != "event": continue
        ev = e["event"]
        if ev["type"] == "Dawn": day = ev["night"]
        if ev["type"] in MINUTES: days.setdefault(str(day), []).append(render(ev, cz))
    return days
def night(choices):
    """Run the night with the players' choices; stop at the first thing only a person can supply."""
    choices = {str(k): (v if isinstance(v, list) else [v]) for k, v in choices.items()}
    while True:
        s = st(); d = pending(s)
        if d is None: stop(s)
        t = d["prompt"]["type"]
        if clerical(s, d): continue
        if t in ("OpenNominations", "NominationsOpen", "RecordVote"): emit({"status": "day", "table": table(s)})
        if d["kind"] == "PlayerAction" and t in CHOOSER:
            field, kind = CHOOSER[t]; n = d["prompt"][field][1:]; c = choices.get(n)
            ask = ASK[field.replace("_", "")]; need = 2 if kind == "FortuneTellerChose" else 1
            if not c or len(c) != need: emit({"status": "reask", "player": int(n), "ask": ask, "reason": f"需要{need}名玩家，收到：{c}"})
            ans = {"type": kind, "players": [f"p{x}" for x in c]} if need == 2 else {"type": kind, "target": f"p{c[0]}"}
            why = submit(s, d, ans)
            if why: emit({"status": "reask", "player": int(n), "ask": ask, "reason": "引擎拒绝了这个选择：" + "；".join(x.get("message", str(x)) for x in why)})
            continue
        decide(s, d)
def day(intents):
    """Resolve the day: Slayer shots in seat order, then nominations from a seat that rotates with the day, votes from the intents.
    Before a vote while someone is about to die, stops once at {status: tally} so those who would raise a hand on that nominee
    can decide having seen the earlier votes, as at a real table; run it again with their answers in the intents.
    Safe to run again after a decide stop: what was already tried today is kept in day_state.json."""
    intents = {str(k): v for k, v in intents.items()}
    path = f"{D}/day_state.json"; ds = json.load(open(path)) if os.path.exists(path) else {}
    def save(): json.dump(ds, open(path, "w"))
    while True:
        s = st(); d = pending(s); v = s["view"]
        if d is None: stop(s)
        t = d["prompt"]["type"]; n = len(s["players"])
        if v["phase"]["kind"] == "Day" and ds.get("day") != v["phase"]["number"]:
            ds = {"day": v["phase"]["number"], "shot": [], "tried": [], "log": [], "asked": []}; save()
        dn = ds.get("day"); log = ds.get("log", [])
        if t == "CloseEyes":
            clerical(s, d)
            emit(dict({"status": "night", "day": dn, "log": log, "minutes": minutes().get(str(dn), [])}, **asks()))
        if t == "AnnounceWin":
            clerical(s, d); s = st()
            emit({"status": "over", "winner": s["report"].get("outcome"), "day": dn, "log": log,
                  "minutes": minutes(s).get(str(dn), []), "delivery": deliver()})
        if clerical(s, d): continue
        if t == "OpenNominations":
            k = next((k for k in sorted(intents, key=int) if intents[k].get("slayerShot") and k not in ds["shot"]), None)
            if k is None:
                why = submit(s, d, {"type": "OpenNominations"})
                if why: stop(s, why, d)
                continue
            ds["shot"].append(k); save()
            why = submit(s, d, {"type": "SlayerShot", "player": f"p{k}", "target": f"p{intents[k]['slayerShot']}"})
            log.append({"slayerShot": [int(k), intents[k]["slayerShot"]], "refused": why}); save()
            continue
        if t == "NominationsOpen":
            p = d["prompt"]; order = [str((dn - 1 + i) % n + 1) for i in range(n)]
            k = next((k for k in order if intents.get(k, {}).get("nominate") and k not in ds["tried"]
                      and f"p{k}" in p["nominators"] and f"p{intents[k]['nominate']}" in p["nominees"]), None)
            if k is None:
                why = submit(s, d, {"type": "CloseNominations"})
                if why: stop(s, why, d)
                continue
            ds["tried"].append(k); save()
            why = submit(s, d, {"type": "Nominated", "nominator": f"p{k}", "nominee": f"p{intents[k]['nominate']}"})
            log.append({"nominator": int(k), "nominee": intents[k]["nominate"], "refused": why}); save()
            continue
        if t == "RecordVote":
            p = d["prompt"]; alive = {x["player"] for x in v["players"] if x["life"] == "Alive"}; nominee = int(p["nominee"][1:])
            if v.get("block") and nominee not in ds.setdefault("asked", []):
                it = lambda x: intents.get(x[1:]) or {}
                ask = [int(x[1:]) for x in p["may_vote"]
                       if (nominee in (it(x).get("voteFor") or []) if x in alive else it(x).get("deadVoteOn") == nominee)]
                if ask:
                    ds["asked"].append(nominee); save()
                    emit({"status": "tally", "nominee": nominee, "block": {"player": int(v["block"]["player"][1:]), "votes": v["block"]["votes"]},
                          "minutes": minutes(s).get(str(dn), []), "ask": ask})
            voters = resolve_voters(nominee, p["may_vote"], alive, intents)
            why = submit(s, d, {"type": "Voted", "voters": voters})
            if why: stop(s, why, d)
            log.append({"votesOn": nominee, "voters": [int(x[1:]) for x in voters]}); save()
            continue
        decide(s, d)
a = sys.argv[1:]
if a[0] == "new":
    setup = json.load(open(f"{D}/setup.json")); code, out = call("POST", "/api/new", dict(setup, players=len(setup["characters"])))
    if code != 200: print("HTTP", code, json.dumps(out, ensure_ascii=False)); sys.exit(1)
    open(f"{D}/game.txt", "w").write(out["game"]); open(f"{D}/says.jsonl", "w").close(); sync(); status()
elif a[0] == "status": status()
elif a[0] == "answer":
    s = st(); d = next((x for x in s["pending"] if x["id"] == int(a[1])), None); snap = None
    if d and d["prompt"].get("type") == "ShowSpyGrimoire":
        # The Grimoire as it stands at the moment the Spy looks; kept only if the engine accepts the answer.
        fake = open(f"{D}/spy_fake.txt").read() if os.path.exists(f"{D}/spy_fake.txt") else None
        snap = grimoire_text(s, names(s), for_player=True) if json.loads(a[2]).get("shown") == "True" else (fake or "（说书人给你看了一份魔典，内容未记录）")
    post("/api/answer", {"decision": int(a[1]), "stateVersion": s["stateVersion"], "answer": json.loads(a[2])})
    if any(x["id"] == int(a[1]) for x in st()["pending"]):
        print(f"REFUSED: decision {a[1]} is still pending; the engine did not accept this answer")
    elif snap is not None:
        path = f"{D}/spy_snapshots.json"; snaps = json.load(open(path)) if os.path.exists(path) else []
        snaps.append(snap); json.dump(snaps, open(path, "w"), ensure_ascii=False)
        if os.path.exists(f"{D}/spy_fake.txt"): os.remove(f"{D}/spy_fake.txt")
elif a[0] == "spyfake": open(f"{D}/spy_fake.txt", "w").write(a[1]); print("ok: the next false Grimoire shown to the Spy")
elif a[0] == "override": post("/api/override", dict(json.loads(a[1]), stateVersion=st()["stateVersion"]))
elif a[0] == "branch": post("/api/branch", {"stateVersion": st()["stateVersion"], "to": int(a[1])})
elif a[0] == "grimoire":
    s = st(); cz = names(s)
    for p in s["view"]["players"]:
        print(p["player"][1:] + "号", cz.get(p["character"], p["character"]), p["alignment"], p["life"], ("以为是" + cz[p["thinks"]]) if p.get("thinks") else "",
              "；".join(f"{x['kind']}" + (f"(由{x['by'][1:]}号)" if x.get("by") else "") for x in p["statuses"]))
elif a[0] == "say":
    s = st(); seq = max(e["seq"] for e in s["log"])
    with open(f"{D}/says.jsonl", "a") as f: f.write(json.dumps({"seq": seq, "phase": phase_zh(s["view"]["phase"]), "player": "p" + a[1].lstrip("p"), "text": a[2]}, ensure_ascii=False) + "\n")
    print("ok")
elif a[0] == "public": print(sync(only="public"))
elif a[0] == "me": print(sync(only="p" + a[1].lstrip("p")))
elif a[0] == "sync": sync(); print("ok")
elif a[0] == "deliver": print(json.dumps(deliver(), ensure_ascii=False))
elif a[0] == "asks": print(json.dumps(asks(), ensure_ascii=False))
elif a[0] == "night": night(arg_json(a[1]))
elif a[0] == "day": day(arg_json(a[1]))
elif a[0] == "minutes": print(json.dumps(minutes(), ensure_ascii=False))
else: sys.exit(__doc__)
