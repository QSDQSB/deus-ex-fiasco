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
"""
import json, os, re, sys, urllib.request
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
def st(): return call("GET", "/api/state")[1]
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
def grimoire_text(s, cz):
    """The whole Grimoire as it stands: what a Spy who looks sees (TB-SPY-SEES-GRIMOIRE)."""
    stz = S.get("statuses", {})
    lines = []
    for p in s["view"]["players"]:
        bits = [f"{p['player'][1:]}号：{cz.get(p['character'], p['character'])}（{fmt(p['alignment'], cz)}，{fmt(p['life'], cz)}）"]
        if p.get("thinks"): bits.append(f"以为自己是{cz.get(p['thinks'], p['thinks'])}")
        for x in p.get("statuses", []):
            name = stz.get(x["kind"], {}).get("zh", x["kind"])
            bits.append(name + (f"（来自{x['by'][1:]}号{cz.get(x.get('character'), '')}）" if x.get("by") else ""))
        lines.append("，".join(bits))
    bluffs = [e["event"]["bluffs"] for e in s["log"] if e["kind"] == "event" and e["event"].get("type") == "DemonInfoShown"]
    if bluffs: lines.append("恶魔的伪装角色：" + fmt(bluffs[-1], cz))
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
    if only is None: open(f"{D}/public.md", "w").write(pubtext)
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
a = sys.argv[1:]
if a[0] == "new":
    setup = json.load(open(f"{D}/setup.json")); code, out = call("POST", "/api/new", dict(setup, players=len(setup["characters"])))
    if code != 200: print("HTTP", code, json.dumps(out, ensure_ascii=False)); sys.exit(1)
    open(f"{D}/says.jsonl", "w").close(); sync(); status()
elif a[0] == "status": status()
elif a[0] == "answer":
    s = st(); d = next((x for x in s["pending"] if x["id"] == int(a[1])), None)
    if d and d["prompt"].get("type") == "ShowSpyGrimoire":
        # Snapshot the actual Grimoire at the moment the Spy looks; deliver hands it to the Spy.
        path = f"{D}/spy_snapshots.json"; snaps = json.load(open(path)) if os.path.exists(path) else []
        fake = open(f"{D}/spy_fake.txt").read() if os.path.exists(f"{D}/spy_fake.txt") else None
        shown = json.loads(a[2]).get("shown")
        snaps.append(grimoire_text(s, names(s)) if shown == "True" else (fake or "（说书人给你看了一份魔典，内容未记录）"))
        json.dump(snaps, open(path, "w"), ensure_ascii=False)
        if os.path.exists(f"{D}/spy_fake.txt"): os.remove(f"{D}/spy_fake.txt")
    post("/api/answer", {"decision": int(a[1]), "stateVersion": s["stateVersion"], "answer": json.loads(a[2])})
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
elif a[0] == "deliver":
    # What each player has newly seen or been told since the last delivery, point-in-time.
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
    json.dump(done, open(path, "w")); print(json.dumps(out, ensure_ascii=False))
