#!/usr/bin/env python3
"""Agent hardware stats: a small curses TUI for the /agent page's eye pane.

Runs locally on the panel host, which is also the hypervisor of the den VM
(`bazzite-console`, 192.168.86.41). One persistent ssh streams the VM side:
a sampler sent on ssh's stdin (nothing is installed in the VM) prints one JSON
line per second. The same sampler code runs here in-process for the host side.

Shown:
  GPU (in the VM, amdgpu sysfs): edge/junction/mem temps, busy %, core clock,
      VRAM MB bar, memory clock, watts/cap. Under that, one bar per live
      Hermes agent or subagent: last priced prompt plus its completion,
      over that model's loaded window capped by config context_length.
  Den VM: per-vCPU bars in two columns, max core and clock, memory bar.
  Host: per-thread strip, total and max, package temps, NVMe temp, load,
      memory bar, disk and network rates, and each VM's qemu CPU and RSS.
  Agent processes: everything in the den container's cgroup
      (agent-den-hermes.service) in the VM, plus everything in the worker's
      cgroup (fpga-lab-worker-watch.service) here: the compiles and runs the
      fpga-lab skill asks for. Short name, then what it is doing.

Stdlib only. q or Ctrl+C quits. A dropped ssh is retried every 3 s.
"""

from __future__ import annotations

import argparse
import curses
import json
import locale
import os
import subprocess
import sys
import threading
import time

DEN = "cbronson@192.168.86.41"
SSH = ["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=8", "-o", "StrictHostKeyChecking=yes",
       "-o", "ClearAllForwardings=yes", "-o", "ServerAliveInterval=5", DEN, "python3", "-u", "-"]
DEN_CGROUP = "agent-den-hermes.service"
HOST_CGROUP = "fpga-lab-worker-watch.service"
ANNEX_DIR = os.path.expanduser("~/.config/tallow/annex")  # id_ed25519, known_hosts, target
ANNEX_FILE = "/run/tallow-annex/sample.json"

# Shared by both sides: the VM runs it with VM=True through ssh; the host execs it.
SAMPLER_LIB = r'''
import glob, json, os, time
HZ = os.sysconf("SC_CLK_TCK")
PAGE = os.sysconf("SC_PAGE_SIZE")
def rd(p, d=None):
    try:
        with open(p) as f: return f.read().strip()
    except OSError: return d
def num(p, d=None, scale=1.0):
    try: return float(rd(p)) / scale
    except (TypeError, ValueError): return d
def gpu():
    out = []
    for dev in sorted(glob.glob("/sys/class/drm/card[0-9]/device")):
        if rd(dev + "/vendor") != "0x1002": continue
        hw = (glob.glob(dev + "/hwmon/hwmon*") or [None])[0]
        g = {"name": rd(dev + "/product_name") or ("AMD " + (rd(dev + "/device") or "?")),
             "busy": num(dev + "/gpu_busy_percent"),
             "vram_used": num(dev + "/mem_info_vram_used", scale=1048576),
             "vram_total": num(dev + "/mem_info_vram_total", scale=1048576),
             "gtt_used": num(dev + "/mem_info_gtt_used", scale=1048576),
             "gtt_total": num(dev + "/mem_info_gtt_total", scale=1048576)}
        if hw:
            for i in (1, 2, 3):
                lab = rd("%s/temp%d_label" % (hw, i))
                if lab:
                    g["t_" + lab] = num("%s/temp%d_input" % (hw, i), scale=1000)
                    g["c_" + lab] = num("%s/temp%d_crit" % (hw, i), scale=1000)
            for i in (1, 2):
                lab = rd("%s/freq%d_label" % (hw, i))
                if lab: g[lab] = num("%s/freq%d_input" % (hw, i), scale=1e6)
            g["watts"] = num(hw + "/power1_average", scale=1e6) or num(hw + "/power1_input", scale=1e6)
            g["watts_cap"] = num(hw + "/power1_cap", scale=1e6)
        out.append(g)
    return out
def cpu_times():
    rows = {}
    with open("/proc/stat") as f:
        for l in f:
            if l.startswith("cpu") and l[3].isdigit():
                p = l.split(); v = list(map(int, p[1:9]))
                rows[int(p[0][3:])] = (v[3] + v[4], sum(v))
    return rows
def mhz():
    with open("/proc/cpuinfo") as f:
        return [float(l.split(":")[1]) for l in f if l.startswith("cpu MHz")]
def mem():
    m = {}
    with open("/proc/meminfo") as f:
        for l in f:
            k, v = l.split(":"); m[k] = int(v.split()[0]) / 1024
    return {"total": m.get("MemTotal"), "avail": m.get("MemAvailable")}
def hwmon():
    out = {"pkg": [], "core_max": None, "nvme": []}
    for h in glob.glob("/sys/class/hwmon/hwmon*"):
        name = rd(h + "/name")
        for t in glob.glob(h + "/temp*_input"):
            v = num(t, scale=1000)
            lab = rd(t.replace("_input", "_label"), "") or ""
            if v is None: continue
            if name == "coretemp":
                if lab.startswith("Package"): out["pkg"].append(v)
                else: out["core_max"] = v if out["core_max"] is None else max(out["core_max"], v)
            elif name == "k10temp":
                if lab == "Tctl": out["pkg"].append(v)
            elif name == "nvme": out["nvme"].append(v)
    return out
def battery():
    """The first laptop battery, or None: percent, state, watts (negative while discharging)."""
    for b in sorted(glob.glob("/sys/class/power_supply/BAT*")):
        pct = num(b + "/capacity")
        if pct is None: continue
        pw = num(b + "/power_now", scale=1e6)
        status = rd(b + "/status", "?")
        if pw is not None and status == "Discharging": pw = -pw
        return {"pct": pct, "status": status, "watts": pw}
    return None
def io():
    d = {"read": 0, "write": 0, "rx": 0, "tx": 0}
    with open("/proc/diskstats") as f:
        for l in f:
            p = l.split()
            n = p[2]
            if (n.startswith("nvme") and "p" not in n[4:]) or (n[:2] in ("sd", "vd") and not n[-1].isdigit()):
                d["read"] += int(p[5]) * 512; d["write"] += int(p[9]) * 512
    with open("/proc/net/dev") as f:
        for l in list(f)[2:]:
            name, rest = l.split(":", 1); name = name.strip()
            if name == "lo" or name.startswith(("virbr", "vnet", "veth", "podman", "docker", "br-", "cni", "tap", "tun")): continue
            p = rest.split(); d["rx"] += int(p[0]); d["tx"] += int(p[8])
    return d
def context(argv):
    """What a process is doing, from its argv: the interpreter dropped, paths shortened."""
    if not argv: return ""
    args = list(argv)
    if os.path.basename(args[0]).startswith(("python", "node", "sh", "bash", "perl")) and len(args) > 1:
        args = args[1:]
        while args and args[0].startswith("-") and args[0] not in ("-c", "-m"): args = args[1:]
    else:
        args = args[1:]
    if args and args[0] == "-c" and len(args) > 1:
        # a bootstrap stub: the tail of the code names what it runs
        code = " ".join(args[1].split())
        return "-c ..." + code[-60:] if len(code) > 60 else "-c " + code
    out = []
    for a in args:
        if "/" in a and " " not in a and not a.startswith("-") and len(a) > 24:
            parts = [x for x in a.rstrip("/").split("/") if x]
            a = ".../" + "/".join(parts[-2:])
        if len(a) > 48: a = a[:45] + "..."
        out.append(a)
    return " ".join(out)
def procs(cgroup_key=None, vms=False):
    """{pid: [name, ticks, rss_mb, context]} for processes whose cgroup contains cgroup_key.
    vms: qemu processes keyed by their guest name instead."""
    out = {}
    for d in glob.glob("/proc/[0-9]*"):
        pid = d[6:]
        try:
            if cgroup_key is not None:
                with open(d + "/cgroup") as f:
                    if cgroup_key not in f.read(): continue
            with open(d + "/stat") as f: s = f.read()
            comm = s[s.index("(") + 1:s.rindex(")")]
            if vms and not comm.startswith("qemu"): continue
            f2 = s[s.rindex(")") + 2:].split()
            ticks = int(f2[11]) + int(f2[12]); rss = int(f2[21]) * PAGE / 1048576
            with open(d + "/cmdline", "rb") as f: argv = [a.decode(errors="replace") for a in f.read().split(b"\0") if a]
            if vms:
                guest = next((a.split("guest=", 1)[1].split(",")[0] for a in argv if "guest=" in a), comm)
                out[pid] = [guest, ticks, rss, ""]
                continue
            name = os.path.basename(argv[0]) if argv else comm
            if name.startswith(("python", "node")) and len(argv) > 1 and not argv[1].startswith("-"):
                name = os.path.basename(argv[1])
            out[pid] = [name or comm, ticks, rss, context(argv)]
        except (OSError, ValueError, IndexError):
            pass
    return out
def rates(a, b, dt):
    out = []
    for pid, (name, t, rss, ctx) in b.items():
        cpu = 100.0 * (t - a[pid][1]) / HZ / dt if pid in a else 0.0
        out.append([round(cpu, 1), name, round(rss), ctx])
    out.sort(key=lambda r: (-r[0], -r[2]))
    return out
class Sampler:
    def __init__(self, cgroup_key, host):
        self.key, self.host = cgroup_key, host
        self.prev = self.snap()
    def snap(self):
        s = {"t": time.time(), "cpu": cpu_times(), "procs": procs(self.key)}
        if self.host:
            s["io"] = io(); s["vms"] = procs(vms=True)
        return s
    def sample(self):
        a, b = self.prev, self.snap(); dt = max(1e-3, b["t"] - a["t"]); self.prev = b
        use = []
        for k in sorted(b["cpu"]):
            if k in a["cpu"]:
                di, dtot = b["cpu"][k][0] - a["cpu"][k][0], b["cpu"][k][1] - a["cpu"][k][1]
                use.append(round(100.0 * (1 - di / dtot), 1) if dtot > 0 else 0.0)
        out = {"cpu": use, "mhz": mhz(), "mem": mem(), "procs": rates(a["procs"], b["procs"], dt)}
        if self.host:
            out["hw"] = hwmon()
            out["io"] = {k: (b["io"][k] - a["io"][k]) / dt / 1048576 for k in b["io"]}
            out["vms"] = rates(a["vms"], b["vms"], dt)
            out["load"] = float(rd("/proc/loadavg", "0").split()[0])
        else:
            out["gpu"] = gpu()
        return out
'''

HERMES_LIB = r'''
import subprocess, urllib.request

# state.db is mode 0600 on the container user's volume. podman unshare reads it
# as the volume owner without entering the container, so a new container id
# does not matter and a timed-out exec cannot leave a python behind.
_hermes_init = {}

def hermes_data(container="agent-den-hermes"):
    path = os.path.expanduser("~/.local/share/agent-den/hermes")
    if container == "agent-den-hermes" and os.path.isdir(path):
        return path
    try:
        proc = subprocess.run(
            ["podman", "inspect", container, "--format",
             '{{range .Mounts}}{{if eq .Destination "/opt/data"}}{{.Source}}{{end}}{{end}}'],
            capture_output=True, text=True, timeout=1.5)
        found = proc.stdout.strip()
        if found and os.path.isdir(found):
            return found
    except Exception:
        pass
    return None

def hermes_init_pid(container="agent-den-hermes"):
    """Host pid of the container's pid 1. A failed lookup is not cached."""
    now = time.time()
    pid, at = _hermes_init.get(container, ("0", 0.0))
    if pid != "0" and now - at < 5 and os.path.exists("/proc/" + pid):
        return pid
    try:
        proc = subprocess.run(
            ["podman", "inspect", container, "--format", "{{.State.Pid}}"],
            capture_output=True, text=True, timeout=3)
        got = proc.stdout.strip()
        if proc.returncode == 0 and got.isdigit() and got != "0":
            _hermes_init[container] = (got, now)
            return got
    except Exception:
        pass
    return "0"

def hermes_ctx(container="agent-den-hermes"):
    """Live Hermes contexts: open surfaces, in-flight turns, and their recent children."""
    data = hermes_data(container)
    found = {"config_ctx": None, "rows": []}
    if data:
        script = r"""
import json, os, sqlite3, sys, time
data = sys.argv[1]
init = sys.argv[2] if len(sys.argv) > 2 else ""

def pid_text(value):
    try:
        return str(int(value))
    except (TypeError, ValueError):
        return ""

def holder_pid(holder):
    for part in str(holder or "").split(":"):
        if part.startswith("pid="):
            return pid_text(part[4:])
    return ""

def anchor_used(raw):
    try:
        anchor = json.loads(raw or "{}").get("_usage_anchor") or {}
        pt = int(anchor.get("prompt_tokens") or 0)
        ct = int(anchor.get("completion_tokens") or 0)
    except (TypeError, ValueError, json.JSONDecodeError):
        return 0
    return pt + ct if pt > 0 else 0

def config_ctx():
    path = os.path.join(data, "config.yaml")
    in_model = False
    try:
        lines = open(path)
    except OSError:
        return None
    for line in lines:
        if line.startswith("model:"):
            in_model = True
            continue
        if in_model and line[:1].isalpha():
            break
        if in_model and line.strip().startswith("context_length:"):
            try:
                return int(line.strip().split(":", 1)[1].split()[0])
            except (ValueError, IndexError):
                return None
    return None

alive = set()
ns = None
if init.isdigit() and init != "0":
    try:
        ns = os.readlink("/proc/" + init + "/ns/pid")
    except OSError:
        ns = None
if ns:
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        try:
            if os.readlink("/proc/" + name + "/ns/pid") != ns:
                continue
            status = open("/proc/" + name + "/status")
        except OSError:
            continue
        for line in status:
            if line.startswith("NSpid:"):
                parts = line.split()
                if len(parts) > 1:
                    alive.add(parts[-1])
                break
        status.close()

con = sqlite3.connect("file:" + os.path.join(data, "state.db") + "?mode=ro", uri=True)
surfaces = {}

def remember(sid, surface):
    if not sid or sid in surfaces and surfaces[sid]:
        return
    surfaces[sid] = surface or surfaces.get(sid)

try:
    blob = json.load(open(os.path.join(data, "runtime", "active_sessions.json")))
except (OSError, ValueError):
    blob = {}
for entry in blob.get("entries") or []:
    if not isinstance(entry, dict) or pid_text(entry.get("pid")) not in alive:
        continue
    meta = entry.get("metadata") if isinstance(entry.get("metadata"), dict) else {}
    surface = entry.get("surface")
    for key in (entry.get("session_id"), meta.get("live_session_id")):
        if not key:
            continue
        hit = con.execute("SELECT id FROM sessions WHERE id=?", (key,)).fetchone()
        if hit:
            remember(hit[0], surface)
            break

now = time.time()
try:
    leases = con.execute("SELECT conversation_id, holder, expires_at FROM session_turn_leases")
except sqlite3.Error:
    leases = []
for sid, holder, expires in leases:
    try:
        fresh = float(expires) > now
    except (TypeError, ValueError):
        fresh = False
    if fresh and holder_pid(holder) in alive and sid:
        remember(sid, None)

parents = list(surfaces)
if parents:
    marks = ",".join("?" for _ in parents)
    kids = con.execute(
        "SELECT id FROM sessions WHERE ended_at IS NULL AND parent_session_id IN (" + marks + ") AND last_activity_at > ?",
        parents + [now - 600])
    for (sid,) in kids:
        remember(sid, None)

rows = []
if surfaces:
    marks = ",".join("?" for _ in surfaces)
    found_rows = con.execute(
        "SELECT id, source, parent_session_id, model, model_config FROM sessions WHERE id IN (" + marks + ")",
        list(surfaces))
    for sid, source, parent, model, cfg in found_rows:
        used = anchor_used(cfg)
        if used <= 0:
            continue
        if parent:
            label = "sub"
        else:
            label = str(surfaces.get(sid) or source or "agent")[:8]
        rows.append({"id": sid, "used": used, "model": model, "label": label})

counts = {}
for row in rows:
    counts[row["label"]] = counts.get(row["label"], 0) + 1
for row in rows:
    if counts[row["label"]] > 1:
        row["label"] = row["label"] + " " + row["id"][-4:]
    del row["id"]
rows.sort(key=lambda row: -row["used"])
print(json.dumps({"config_ctx": config_ctx(), "rows": rows}))
"""
        try:
            proc = subprocess.run(
                ["podman", "unshare", "python3", "-", data, hermes_init_pid(container)],
                input=script, capture_output=True, text=True, timeout=4)
            if proc.returncode == 0 and proc.stdout.strip():
                found = json.loads(proc.stdout.strip().splitlines()[-1])
        except Exception:
            pass
    loaded = {}
    try:
        with urllib.request.urlopen("http://127.0.0.1:1234/api/v0/models", timeout=0.25) as resp:
            body = json.loads(resp.read().decode())
        for item in body.get("data") or []:
            if not isinstance(item, dict) or item.get("state") != "loaded":
                continue
            if "embed" in (item.get("id") or ""):
                continue
            try:
                length = int(item.get("loaded_context_length") or item.get("max_context_length") or 0)
            except (TypeError, ValueError):
                length = 0
            if length > 0 and item.get("id"):
                loaded[item["id"]] = length
    except Exception:
        pass
    try:
        config_ctx = int(found.get("config_ctx") or 0)
    except (TypeError, ValueError):
        config_ctx = 0
    rows = []
    for row in found.get("rows") or []:
        if not isinstance(row, dict):
            continue
        try:
            used = int(row.get("used") or 0)
        except (TypeError, ValueError):
            continue
        nums = []
        if row.get("model") in loaded:
            nums.append(loaded[row["model"]])
        if config_ctx > 0:
            nums.append(config_ctx)
        if used > 0 and nums:
            rows.append({"used": used, "total": min(nums), "label": row.get("label") or ""})
    rows.sort(key=lambda row: -row["used"])
    return {"rows": rows}

'''

SAMPLER_VM = SAMPLER_LIB + HERMES_LIB + r'''
s = Sampler("%s", host=False)
while True:
    time.sleep(1.0)
    snap = s.sample()
    try:
        snap["ctx"] = hermes_ctx()
    except Exception:
        pass
    print(json.dumps(snap), flush=True)
''' % DEN_CGROUP

# hermes-1 (the annex): the den's sub-agent models. annex-llm (GPU chat router),
# annex-aux (CPU helpers) and annex-sdr (radio broker) are systemd user services
# of the account `hermes`, each a llama.cpp router (or the broker) inside a
# no-network bubblewrap jail. This runs as that account, outside the jails, and
# only READS: cgroup files, /proc, amdgpu sysfs, and the tail of each service's
# log (numbers only; no prompt text is kept). It opens no socket and holds no
# API key. `--annex-emit` writes the newest line to a world-readable file, so the
# display user needs neither the account nor the key.
ANNEX_SERVICES = ("llm", "aux", "sdr")
SAMPLER_ANNEX = SAMPLER_LIB + r'''
import re
LOGDIR = os.path.expanduser("~/annex/log")
SERVICES = %r
ANNEX_KEY = %r

def service_cgroup(svc):
    hits = glob.glob("/sys/fs/cgroup/user.slice/user-%%d.slice/user@%%d.service/**/annex-%%s.service" %% (os.getuid(), os.getuid(), svc), recursive=True)
    return hits[0] if hits else None

def arg(argv, *names):
    for i, a in enumerate(argv):
        for n in names:
            if a == n and i + 1 < len(argv): return argv[i + 1]
            if a.startswith(n + "="): return a.split("=", 1)[1]
    return None

LINE = re.compile(r"^\[\s*(\d+)\]\s+slot\s+\S+:\s+id\s+(\d+)\s+\|\s+task\s+(-?\d+)\s+\|\s+(.*)$")
def log_state(svc):
    """{port: {"n": last n_tokens, "ctx": n_ctx_slot, "busy": bool}} from the newest 256 KB of the log."""
    out = {}
    try:
        with open("%%s/%%s.log" %% (LOGDIR, svc), "rb") as f:
            f.seek(0, 2); size = f.tell(); f.seek(max(0, size - 262144))
            text = f.read().decode("utf-8", "replace")
    except OSError:
        return out
    for line in text.splitlines():
        m = LINE.match(line)
        if not m: continue
        st = out.setdefault(m.group(1), {"n": None, "ctx": None, "busy": False})
        body = m.group(4)
        if body.startswith("new prompt"):
            c = re.search(r"n_ctx_slot = (\d+)", body); n = re.search(r"task\.n_tokens = (\d+)", body)
            if c: st["ctx"] = int(c.group(1))
            if n: st["n"] = int(n.group(1))
            st["busy"] = True
        elif body.startswith("processing task"):
            st["busy"] = True
        elif body.startswith("stop processing") or body.startswith("release"):
            n = re.search(r"n_tokens = (\d+)", body)
            if n: st["n"] = int(n.group(1))
            st["busy"] = False
    return out

def usb_dongle():
    for d in glob.glob("/sys/bus/usb/devices/*"):
        if rd(d + "/idVendor") == "0bda" and rd(d + "/idProduct") in ("2838", "2832"): return True
    return False

class Annex:
    def __init__(self):
        self.prev = {}
    def service(self, svc, dt):
        cg = service_cgroup(svc)
        row = {"name": svc, "active": False, "models": []}
        if not cg: return row
        pids = [p for p in (rd(cg + "/cgroup.procs", "") or "").split() if p.isdigit()]
        row["active"] = bool(pids)
        row["mem"] = num(cg + "/memory.current", scale=1048576)
        cap = rd(cg + "/memory.max")
        row["mem_max"] = float(cap) / 1048576 if cap and cap.isdigit() else None
        usec = None
        for l in (rd(cg + "/cpu.stat", "") or "").splitlines():
            if l.startswith("usage_usec"): usec = int(l.split()[1])
        prev = self.prev.get(svc)
        self.prev[svc] = (time.time(), usec)
        row["cpu"] = round(100.0 * (usec - prev[1]) / 1e6 / max(1e-3, time.time() - prev[0]), 1) if prev and usec is not None and prev[1] is not None else 0.0
        if svc == "sdr":
            row["dongle"] = usb_dongle()
            return row
        state = log_state(svc)
        for pid in pids:
            argv = [a.decode(errors="replace") for a in (open("/proc/%%s/cmdline" %% pid, "rb").read().split(b"\0") if os.path.exists("/proc/%%s/cmdline" %% pid) else []) if a]
            if not argv or "llama-server" not in argv[0]: continue
            port = arg(argv, "--port")
            model = arg(argv, "--alias", "-a") or os.path.basename(arg(argv, "--model", "-m") or "")
            if not model or port is None: continue          # the router itself has no --port
            st = state.get(port, {})
            ctx = arg(argv, "--ctx-size", "-c")
            row["models"].append({"name": model.replace(".gguf", ""), "ctx": int(ctx) if ctx and ctx.isdigit() else st.get("ctx"),
                                  "n": st.get("n"), "busy": bool(st.get("busy"))})
        return row
    def sample(self, dt):
        return [self.service(s, dt) for s in SERVICES]

s = Sampler(ANNEX_KEY, host=True)
a = Annex()
while True:
    time.sleep(1.0)
    snap = s.sample()
    snap["batt"] = battery()
    snap["gpu"] = gpu()
    try:
        snap["annex"] = a.sample(1.0)
    except Exception:
        snap["annex"] = []
    print(json.dumps(snap), flush=True)
''' % (ANNEX_SERVICES, "annex-")

class Den:
    """Latest remote sample, kept fresh by a reader thread over one persistent ssh.

    The den gets SAMPLER_VM on stdin. The annex runs a forced command on its end
    (`script=None`): nothing is sent, and it streams the sampler's newest line."""

    name = "den"

    def __init__(self, argv: list[str] | None = None, script: str | None = SAMPLER_VM, name: str = "den") -> None:
        self.argv = argv or SSH
        self.script = script
        self.name = name
        self.sample: dict | None = None
        self.at = 0.0
        self.state = "connecting"
        self.err = ""  # last non-empty line ssh wrote to stderr
        threading.Thread(target=self.run, daemon=True).start()

    def _drain(self, stream) -> None:
        for line in stream:
            line = line.strip()
            if line:
                self.err = line

    def status(self, width: int) -> str:
        """The DEN line when no sample is on screen: the state, then ssh's last complaint."""
        if self.state == "reconnecting":
            text = self.name + " reconnecting"
        elif self.state == "connecting":
            text = self.name + " connecting"
        else:
            text = "waiting for the first sample…"
        if self.err:
            text += ": " + self.err
        return text[: max(0, width)]

    def run(self) -> None:
        while True:
            try:
                proc = subprocess.Popen(self.argv, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                        stderr=subprocess.PIPE, text=True)
                self.err = ""
                threading.Thread(target=self._drain, args=(proc.stderr,), daemon=True).start()
                if self.script:
                    proc.stdin.write(self.script)
                proc.stdin.close()
                self.state = "live"
                for line in proc.stdout:
                    try:
                        self.sample = json.loads(line)
                        self.at = time.time()
                    except ValueError:
                        pass
                proc.wait()
            except OSError as exc:
                self.err = str(exc).strip() or "ssh failed to start"
            self.state = "reconnecting"
            time.sleep(3)


class FileFeed:
    """The annex sample from a file the sampler service rewrites each second.

    Used on hermes-1 itself, where the display user reads /run/tallow-annex/
    and never touches podman. A file older than 4 s counts as a dead sampler."""

    def __init__(self, path: str = ANNEX_FILE, name: str = "annex") -> None:
        self.path, self.name = path, name
        self.sample: dict | None = None
        self.at = 0.0
        self.state = "connecting"
        self.err = ""
        threading.Thread(target=self.run, daemon=True).start()

    def status(self, width: int) -> str:
        text = f"{self.name} {self.state}" + (": " + self.err if self.err else "")
        return text[: max(0, width)]

    def run(self) -> None:
        while True:
            try:
                with open(self.path) as f:
                    body = json.loads(f.read())
                self.sample, self.at = body, os.stat(self.path).st_mtime
                self.state, self.err = "live", ""
            except (OSError, ValueError) as exc:
                self.state, self.err = "waiting", str(exc)[:80]
            time.sleep(1.0)


def annex_argv() -> list[str] | None:
    """ssh to hermes-1's forced command, from ~/.config/tallow/annex. None when not set up."""
    try:
        with open(os.path.join(ANNEX_DIR, "target")) as f:
            target = f.read().strip()
    except OSError:
        return None
    key, known = os.path.join(ANNEX_DIR, "id_ed25519"), os.path.join(ANNEX_DIR, "known_hosts")
    if not target or not os.path.exists(key) or not os.path.exists(known):
        return None
    return ["ssh", "-F", "/dev/null", "-i", key, "-o", "IdentitiesOnly=yes", "-o", "BatchMode=yes",
            "-o", "UserKnownHostsFile=" + known, "-o", "StrictHostKeyChecking=yes",
            "-o", "ConnectTimeout=8", "-o", "ClearAllForwardings=yes", "-o", "ServerAliveInterval=5", target]


def emit_annex(path: str) -> None:
    """Run SAMPLER_ANNEX and keep `path` at its newest line (write, then rename)."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    proc = subprocess.Popen([sys.executable, "-u", "-"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    proc.stdin.write(SAMPLER_ANNEX)
    proc.stdin.close()
    tmp = path + ".tmp"
    for line in proc.stdout:
        with open(tmp, "w") as f:
            f.write(line)
        os.replace(tmp, path)
    sys.exit(proc.wait() or 1)  # systemd restarts the unit


class Host:
    """The same sampler, in-process, for this machine."""

    def __init__(self) -> None:
        ns: dict = {}
        exec(compile(SAMPLER_LIB, "sampler", "exec"), ns)
        self.sampler = ns["Sampler"](HOST_CGROUP, host=True)
        self.sample: dict | None = None
        threading.Thread(target=self.run, daemon=True).start()

    def run(self) -> None:
        while True:
            time.sleep(1.0)
            try:
                self.sample = self.sampler.sample()
            except Exception:  # a vanished /proc entry must not kill the pane
                pass


# ---------------------------------------------------------------- drawing

BLOCKS = " ▏▎▍▌▋▊▉█"
SPARK = " ▁▂▃▄▅▆▇█"
# The Linux console (TERM=linux, hermes-1's tty) has no eighth blocks and no
# ellipsis or em dash in its fonts; use glyphs from the VGA set instead.
CONSOLE = os.environ.get("TERM") == "linux"
if CONSOLE:
    BLOCKS = " ░░░▌▌▌▌█"
    SPARK = " ░░▒▒▓▓██"
GLYPHS = str.maketrans({"…": "~", "—": "-"}) if CONSOLE else {}


def bar(frac: float, width: int) -> str:
    frac = max(0.0, min(1.0, frac or 0.0))
    full = frac * width
    whole = int(full)
    part = int((full - whole) * 8)
    s = "█" * whole + (BLOCKS[part] if whole < width and part else "")
    return s.ljust(width, "·")


def level(frac: float) -> int:
    return 3 if frac >= 0.85 else 2 if frac >= 0.6 else 1


def temp_level(c: float | None, warm: float, hot: float) -> int:
    if c is None:
        return 4
    return 3 if c >= hot else 2 if c >= warm else 1


def fmt(v, unit: str = "", nd: int = 0) -> str:
    return "—" if v is None else f"{v:.{nd}f}{unit}"


def clip(text: str, width: int) -> str:
    """Fit text to width. A `-c` code tail keeps its end, where the module name is."""
    if len(text) <= width:
        return text
    if text.startswith("-c "):
        return "…" + text[-(width - 1):]
    return text[: width - 1] + "…"


def mb(v: float) -> str:
    return f"{v:.0f}M" if v < 10000 else f"{v / 1024:.1f}G"


class Screen:
    def __init__(self, scr) -> None:
        self.scr = scr
        self.y = 0
        self.h, self.w = scr.getmaxyx()
        self.w = max(30, self.w - 1)

    def line(self, parts: list[tuple[str, int]]) -> None:
        x = 0
        for text, attr in parts:
            if self.y < self.h and x < self.w:
                try:
                    self.scr.addstr(self.y, x, text.translate(GLYPHS)[: self.w - x], attr)
                except curses.error:
                    pass
            x += len(text)
        self.y += 1


def live_ctx(ctx) -> list[tuple[int, int, str]]:
    """(used, window, label) per live agent or subagent, biggest first, at most 8."""
    live = []
    for row in (ctx.get("rows") if isinstance(ctx, dict) else None) or []:
        if not isinstance(row, dict):
            continue
        try:
            used_n, total_n = int(row.get("used")), int(row.get("total"))
        except (TypeError, ValueError):
            continue
        if used_n > 0 and total_n > 0:
            live.append((min(used_n, total_n), total_n, str(row.get("label") or "")))
    live.sort(key=lambda row: -row[0])
    return live[:8]


def draw_ctx(S: "Screen", live: list, bw: int) -> None:
    C = curses.color_pair
    dim, bold = curses.A_DIM, curses.A_BOLD
    if not live:
        S.line([("  ctx  ", dim), ("—", dim)])
    elif len(live) == 1:
        shown, total_n, _label = live[0]
        frac = shown / total_n
        S.line([("  ctx  ", dim), (bar(frac, bw), C(level(frac))), (f" {shown}/{total_n}", bold)])
    else:
        bar_w = max(8, bw - 10)
        for shown, total_n, label in live:
            frac = shown / total_n
            S.line([("  ctx  ", dim), (bar(frac, bar_w), C(level(frac))),
                    (f" {shown}/{total_n} {label}", bold)])


def draw_gpu(S: "Screen", g: dict, bw: int) -> None:
    C = curses.color_pair
    dim, bold = curses.A_DIM, curses.A_BOLD
    head = C(5) | bold
    w = S.w
    S.line([("GPU  ", head), (g.get("name", "?")[: w - 5], bold)])
    temps = []
    for key, label, warm in (("edge", "core", 70), ("junction", "junc", 85), ("mem", "mem", 85)):
        t, crit = g.get("t_" + key), g.get("c_" + key)
        hot = crit - 5 if crit else warm + 15
        temps += [(f"  {label} ", dim), (fmt(t, "°"), C(temp_level(t, warm, hot)) | bold)]
        if crit:
            temps += [(f"/{crit:.0f}", dim)]
    S.line([("  temp", dim)] + temps)
    busy = (g.get("busy") or 0) / 100
    S.line([("  core ", dim), (bar(busy, bw), C(level(busy))), (f" {busy * 100:3.0f}%", bold),
            (f" {fmt(g.get('sclk')):>5}MHz", dim)])
    used, total = g.get("vram_used"), g.get("vram_total")
    frac = (used or 0) / total if total else 0
    S.line([("  vram ", dim), (bar(frac, bw), C(level(frac))), (f" {fmt(used)}/{fmt(total)} MB", bold)])
    watts, cap = g.get("watts"), g.get("watts_cap")
    S.line([("  mclk ", dim), (f"{fmt(g.get('mclk'))} MHz", 0), ("   power ", dim),
            (f"{fmt(watts)}/{fmt(cap)} W", C(level((watts or 0) / cap if cap else 0)) | bold)])
    gtt, gtt_total = g.get("gtt_used"), g.get("gtt_total")
    if gtt_total and gtt_total > 1024 and (g.get("vram_total") or 0) < 2048:  # an APU: the shared pool is the real limit
        f = (gtt or 0) / gtt_total
        S.line([("  gtt  ", dim), (bar(f, bw), C(level(f))), (f" {fmt(gtt)}/{fmt(gtt_total)} MB", bold)])


def fresh(feed) -> bool:
    return bool(feed and feed.at and time.time() - feed.at <= 4)


def draw(scr, den: Den | None, host: Host | None, annex=None) -> None:
    scr.erase()
    S = Screen(scr)
    w = S.w
    C = curses.color_pair
    dim, bold = curses.A_DIM, curses.A_BOLD
    head = C(5) | bold
    v = den.sample if den else None
    hs = host.sample if host else None
    an = annex.sample if annex and fresh(annex) else None
    title = [("▌", head), (" agent hardware  ", bold)]
    if den:
        title.append(("den " + ("live" if fresh(den) else den.state) + "  ", C(1 if fresh(den) else 2) | dim))
    if annex:
        title.append(("annex " + ("live" if fresh(annex) else annex.state), C(1 if fresh(annex) else 2) | dim))
    S.line(title)
    bw = max(8, w - 24)

    for g in (v or {}).get("gpu") or []:
        draw_gpu(S, g, bw)

    if v:
        draw_ctx(S, live_ctx((v or {}).get("ctx")), bw)

    if v:
        cpu, mhz = v.get("cpu") or [], v.get("mhz") or []
        if cpu:
            S.line([("DEN  ", head), (f"{len(cpu)} vCPU", bold), ("  max ", dim),
                    (f"{max(cpu):3.0f}%", C(level(max(cpu) / 100)) | bold), (" @ ", dim),
                    (f"{fmt(max(mhz) if mhz else None)} MHz", 0)])
            half = (len(cpu) + 1) // 2
            cw = max(4, (w - 8) // 2 - 4)
            for i in range(half):
                parts = []
                for j in (i, i + half):
                    if j < len(cpu):
                        f = cpu[j] / 100
                        parts += [(f" {j:>2} ", dim), (bar(f, cw), C(level(f))), (" ", 0)]
                S.line(parts)
        m = v.get("mem") or {}
        if m.get("total"):
            used = m["total"] - (m.get("avail") or 0)
            f = used / m["total"]
            S.line([("  mem  ", dim), (bar(f, bw - 1), C(level(f))),
                    (f" {used / 1024:4.1f}/{m['total'] / 1024:.1f}G", bold)])
            S.line([("       ", 0), (f"{fmt(m.get('avail'))} MB free", dim)])
    elif den:
        S.line([("DEN  ", head), (den.status(w - 5), dim)])

    if hs:
        cpu = hs.get("cpu") or []
        hw = hs.get("hw") or {}
        if cpu:
            avg = sum(cpu) / len(cpu)
            S.line([("HOST ", head), (f"{len(cpu)} threads", bold), ("  avg ", dim),
                    (f"{avg:3.0f}%", C(level(avg / 100)) | bold), ("  max ", dim),
                    (f"{max(cpu):3.0f}%", C(level(max(cpu) / 100))),
                    ("  load ", dim), (f"{hs.get('load', 0):.1f}", 0)])
            strip = "".join(SPARK[min(8, int(c / 100 * 8 + 0.5))] for c in cpu)
            S.line([("  ", 0), (strip[: w - 4], C(level(max(cpu) / 100)))])
        pk = hw.get("pkg") or []
        S.line([("  temp", dim), ("  pkg ", dim),
                (" ".join(f"{t:.0f}°" for t in pk) or "—", C(temp_level(max(pk) if pk else None, 70, 85)) | bold),
                ("  core ", dim), (fmt(hw.get("core_max"), "°"), C(temp_level(hw.get("core_max"), 70, 85)) | bold),
                ("  nvme ", dim), (" ".join(f"{t:.0f}°" for t in hw.get("nvme") or []) or "—",
                                    C(temp_level(max(hw.get("nvme") or [0]), 55, 70)))])
        m = hs.get("mem") or {}
        if m.get("total"):
            used = m["total"] - (m.get("avail") or 0)
            f = used / m["total"]
            S.line([("  mem  ", dim), (bar(f, bw - 1), C(level(f))),
                    (f" {used / 1024:4.1f}/{m['total'] / 1024:.0f}G", bold)])
            S.line([("       ", 0), (f"{fmt(m.get('avail'))} MB free  DDR4 RDIMM", dim)])
        io = hs.get("io") or {}
        S.line([("  disk ", dim), (f"r {io.get('read', 0):5.1f} w {io.get('write', 0):5.1f} MB/s", 0),
                ("   net ", dim), (f"↓{io.get('rx', 0):5.2f} ↑{io.get('tx', 0):5.2f} MB/s", 0)])
        vms = hs.get("vms") or []
        if vms:
            col = max(20, (w - 5) // 2)
            for i in range(0, len(vms), 2):
                parts = [("VMS  " if i == 0 else "     ", head)]
                for c, name, r, _ in vms[i:i + 2]:
                    cell = f"{name[:col - 13]} "
                    parts += [(cell, bold if "bazzite" in name else 0),
                              (f"{c:4.0f}% {mb(r):>5}".ljust(col - len(cell)), C(level(min(1.0, c / 800))) | dim)]
                S.line(parts)

    if an:
        cpu = an.get("cpu") or []
        hw = an.get("hw") or {}
        avg = sum(cpu) / len(cpu) if cpu else 0
        S.line([("ANNEX", head), (" hermes-1  ", bold), (f"{len(cpu)} threads", dim), ("  avg ", dim),
                (f"{avg:3.0f}%", C(level(avg / 100)) | bold), ("  load ", dim), (f"{an.get('load', 0):.1f}", 0)])
        if cpu:
            strip = "".join(SPARK[min(8, int(c / 100 * 8 + 0.5))] for c in cpu)
            S.line([("  ", 0), (strip[: w - 4], C(level(max(cpu) / 100)))])
        pk = hw.get("pkg") or []
        parts = [("  temp", dim), ("  pkg ", dim),
                 (" ".join(f"{t:.0f}°" for t in pk) or "—", C(temp_level(max(pk) if pk else None, 70, 90)) | bold),
                 ("  nvme ", dim), (" ".join(f"{t:.0f}°" for t in hw.get("nvme") or []) or "—",
                                     C(temp_level(max(hw.get("nvme") or [0]), 55, 70)))]
        bat = an.get("batt")
        if bat:
            low = bat["pct"] < 20 and bat["status"] == "Discharging"
            parts += [("  batt ", dim), (f"{bat['pct']:.0f}%", C(3 if low else 1) | bold),
                      (f" {bat['status'].lower()}", dim)]
            if bat.get("watts") is not None:
                parts += [(f" {bat['watts']:+.1f}W", dim)]
        S.line(parts)
        m = an.get("mem") or {}
        if m.get("total"):
            used = m["total"] - (m.get("avail") or 0)
            f = used / m["total"]
            S.line([("  mem  ", dim), (bar(f, bw - 1), C(level(f))),
                    (f" {used / 1024:4.1f}/{m['total'] / 1024:.0f}G", bold)])
        for g in an.get("gpu") or []:
            draw_gpu(S, g, bw)
        services = [r for r in an.get("annex") or [] if isinstance(r, dict)]
        ctx_rows = []
        for r in services:
            up = r.get("active")
            cap = r.get("mem_max")
            line = [("  " + str(r.get("name", "?")).ljust(4), bold),
                    (" up  " if up else " DOWN", C(1 if up else 3) | (0 if up else bold))]
            if up:
                line += [(f" cpu {r.get('cpu', 0):4.0f}%", dim),
                         (f"  mem {fmt(r.get('mem'))}" + (f"/{cap:.0f}" if cap else "") + " MB", dim)]
            if r.get("name") == "sdr" and up:
                line += [("  dongle ", dim), ("yes" if r.get("dongle") else "unplugged", C(1 if r.get("dongle") else 2))]
            S.line(line)
            for mdl in r.get("models") or []:
                busy = mdl.get("busy")
                S.line([("     ", 0), ("● " if busy else "○ ", C(2 if busy else 4)),
                        (str(mdl.get("name", "?"))[: max(8, w - 24)], bold if busy else 0),
                        (" working" if busy else " loaded", C(2) if busy else dim)])
                if mdl.get("n") and mdl.get("ctx"):
                    ctx_rows.append({"used": mdl["n"], "total": mdl["ctx"], "label": str(mdl.get("name", ""))[:14]})
        if ctx_rows:
            draw_ctx(S, live_ctx({"rows": ctx_rows}), bw)
    elif annex:
        S.line([("ANNEX", head), (" " + annex.status(w - 6), dim)])

    # Agent processes: den container, host worker, and hermes-1's containers, one table.
    rows = ([("den", r) for r in (v or {}).get("procs") or []]
            + [("host", r) for r in (hs or {}).get("procs") or []]
            + [("ann", r) for r in (an or {}).get("procs") or []])
    rows.sort(key=lambda x: (-x[1][0], -x[1][2]))
    if rows:
        nw = 12
        cw = max(10, w - nw - 22)
        S.line([("AGENT", head), (f" {len(rows)} procs", dim)])
        S.line([(f"  {'at':<4} {'name':<{nw}} {'doing':<{cw}} {'cpu':>5} {'rss':>6}", dim)])
        for where, (c, name, rss, ctx) in rows:
            if S.y >= S.h:
                break
            S.line([("  ", 0), (f"{where:<4} ", C({"den": 5, "ann": 2}.get(where, 4)) | dim), (f"{name[:nw]:<{nw}} ", bold),
                    (f"{clip(ctx, cw):<{cw}} ", dim if c < 1 else 0),
                    (f"{c:4.0f}%", C(level(min(1.0, c / 100))) if c >= 1 else dim), (f" {mb(rss):>6}", dim)])
    scr.noutrefresh()


def main(scr, args: argparse.Namespace) -> None:
    curses.curs_set(0)
    curses.use_default_colors()
    for n, fg in ((1, curses.COLOR_GREEN), (2, curses.COLOR_YELLOW), (3, curses.COLOR_RED),
                  (4, curses.COLOR_WHITE), (5, curses.COLOR_CYAN)):
        curses.init_pair(n, fg, -1)
    scr.timeout(500)
    den = None if args.no_den else Den()
    host = None if args.no_host else Host()
    annex = None
    if args.annex_file:
        annex = FileFeed(args.annex_file)
    elif not args.no_annex and (argv := annex_argv()):
        annex = Den(argv, script=None, name="annex")
    while True:
        draw(scr, den, host, annex)
        curses.doupdate()
        if scr.getch() in (ord("q"), 3):
            return


def parse(argv: list[str] | None = None) -> argparse.Namespace:
    ap = argparse.ArgumentParser(description="Agent hardware monitor (curses).")
    ap.add_argument("--no-den", action="store_true", help="skip the den VM (no ssh to it)")
    ap.add_argument("--no-host", action="store_true", help="skip this machine's own panel-host sampler")
    ap.add_argument("--no-annex", action="store_true", help="skip hermes-1 even when ~/.config/tallow/annex is set up")
    ap.add_argument("--annex-file", metavar="PATH", help="read hermes-1's sample from a file (on hermes-1 itself)")
    ap.add_argument("--laptop", action="store_true",
                    help="hermes-1's own screen: --no-den --no-host --annex-file " + ANNEX_FILE)
    ap.add_argument("--annex-emit", metavar="PATH",
                    help="run the hermes-1 sampler (as the account `hermes`) and keep PATH at its newest line")
    args = ap.parse_args(argv)
    if args.laptop:
        args.no_den = args.no_host = True
        args.annex_file = args.annex_file or ANNEX_FILE
    return args


if __name__ == "__main__":
    locale.setlocale(locale.LC_ALL, "")
    opts = parse()
    if opts.annex_emit:
        emit_annex(opts.annex_emit)
    try:
        curses.wrapper(main, opts)
    except KeyboardInterrupt:
        pass
