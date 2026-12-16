"""Generate docs/demo.svg: animated terminal recording of an ecsh session (demo data).

Usage: python docs/make_demo.py [output.svg]

Text, glyphs and colors mirror ecsh's real output (dialoguer ColorfulTheme).
The version comes from Cargo.toml; update the frames below when ecsh's output changes.
"""
import re
import sys
from html import escape
from pathlib import Path

OUT = sys.argv[1] if len(sys.argv) > 1 else Path(__file__).with_name("demo.svg")

# Version shown in the banner, read from Cargo.toml
CARGO_TOML = (Path(__file__).parent.parent / "Cargo.toml").read_text(encoding="utf-8")
VERSION = re.search(r'^version\s*=\s*"([^"]+)"', CARGO_TOML, re.M).group(1)

W, FONT, LINE_H = 1100, 13, 19
PAD_X, TOP = 18, 52  # text origin below the title bar
ROWS = 17
H = TOP + ROWS * LINE_H + 16
TOTAL = 17.0  # loop length, seconds

PROFILE, CLUSTER = "prod", "prod-cluster"
PROFILES = [("dev", "dev-cluster"), ("prod", "prod-cluster"), ("staging", "staging-cluster")]
SERVICES = ["api-gateway", "billing-worker", "notifications", "orders-service", "web-frontend"]
TASKS = ["3f9c2a7e5b1d4c8a9e6f0b2d7a4c1e85", "8b1e4d6c2a9f47e0b3c5d8a1f6e2b9c4"]
SERVICE, TASK = SERVICES[3], TASKS[1]


def plain(text, cls=None):
    return [(text, cls)]


def prompt_active(label):
    return [("? ", "yellow"), (label, "bold"), (" ›", "dim")]


def prompt_done(label, value):
    return [("✔ ", "green"), (label, "bold"), (" · ", "dim"), (value, "green")]


def menu(items, cursor):
    rows = []
    for i, item in enumerate(items):
        if i == cursor:
            rows.append([("❯ ", "green"), (item, "cyan")])
        else:
            rows.append([("  " + item, None)])
    return rows


def command(text):
    return [plain("Running command:"), plain(text, "dim")]


BANNER = [
    [("$ ", "green"), ("ecsh", None)],
    plain(f"AWS ECS Shell - v{VERSION}"),
    plain(""),
    plain("Loading configuration file /home/dev/.ecsh"),
]
PROFILE_LABELS = [f"{p} -> {c}" for p, c in PROFILES]
LIST_SERVICES = f"aws ecs list-services --output text --profile {PROFILE} --cluster {CLUSTER}"
LIST_TASKS = (f"aws ecs list-tasks --output text --profile {PROFILE} --cluster {CLUSTER} "
              f"--service-name {SERVICE}")
EXEC = (f"aws ecs execute-command --profile {PROFILE} --cluster {CLUSTER} --task {TASK} "
        f"--interactive --command /bin/sh")

after_profile = [prompt_done("Select Profile", f"{PROFILE} -> {CLUSTER}"),
                 plain(f"Connect to Cluster: {CLUSTER}"), *command(LIST_SERVICES)]
after_service = [*after_profile, prompt_done("Select Service", SERVICE), *command(LIST_TASKS)]
after_task = [*after_service, prompt_done("Select Task", TASK), *command(EXEC),
              plain("Launching shell...")]

# (duration seconds, lines)
frames = [
    (0.9, [[("$ ", "green"), ("█", "cursor")]]),
    (0.7, [[("$ ", "green"), ("ecsh", None), ("█", "cursor")]]),
    (1.4, [*BANNER, prompt_active("Select Profile"), *menu(PROFILE_LABELS, 0)]),
    (1.1, [*BANNER, prompt_active("Select Profile"), *menu(PROFILE_LABELS, 1)]),
    (1.4, [*BANNER, *after_profile, prompt_active("Select Service"), *menu(SERVICES, 0)]),
    (0.6, [*BANNER, *after_profile, prompt_active("Select Service"), *menu(SERVICES, 1)]),
    (0.6, [*BANNER, *after_profile, prompt_active("Select Service"), *menu(SERVICES, 2)]),
    (1.2, [*BANNER, *after_profile, prompt_active("Select Service"), *menu(SERVICES, 3)]),
    (1.3, [*BANNER, *after_service, prompt_active("Select Task"), *menu(TASKS, 0)]),
    (1.2, [*BANNER, *after_service, prompt_active("Select Task"), *menu(TASKS, 1)]),
]
frames.append((TOTAL - sum(d for d, _ in frames), [*BANNER, *after_task]))

for _, lines in frames:
    assert len(lines) <= ROWS, len(lines)


def pct(t):
    return f"{100 * t / TOTAL:.3f}%"


css, groups = [], []
start = 0.0
for i, (dur, lines) in enumerate(frames):
    end = start + dur
    # visible only in [start, end); hard cuts like a real terminal redraw
    if i == 0:
        kf = f"0%{{opacity:1}} {pct(end)}{{opacity:1}} {pct(end + 0.001)}{{opacity:0}} 100%{{opacity:0}}"
    elif i == len(frames) - 1:
        kf = f"0%{{opacity:0}} {pct(start - 0.001)}{{opacity:0}} {pct(start)}{{opacity:1}} 100%{{opacity:1}}"
    else:
        kf = (f"0%{{opacity:0}} {pct(start - 0.001)}{{opacity:0}} {pct(start)}{{opacity:1}} "
              f"{pct(end)}{{opacity:1}} {pct(end + 0.001)}{{opacity:0}} 100%{{opacity:0}}")
    css.append(f"@keyframes k{i}{{{kf}}} .f{i}{{opacity:{1 if i == 0 else 0};"
               f"animation:k{i} {TOTAL}s linear infinite}}")

    rows = []
    for r, segs in enumerate(lines):
        y = TOP + r * LINE_H
        spans = "".join(
            f'<tspan class="{c}">{escape(t)}</tspan>' if c else escape(t) for t, c in segs)
        rows.append(f'<text x="{PAD_X}" y="{y}">{spans}</text>')
    groups.append(f'<g class="f{i}">{"".join(rows)}</g>')
    start = end

svg = f"""<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-label="ecsh demo: pick a profile, a service and a task with the arrow keys, then a shell opens on the ECS task">
<style>
text{{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,"Liberation Mono","DejaVu Sans Mono",monospace;font-size:{FONT}px;fill:#c9d1d9;white-space:pre}}
.bold{{font-weight:700;fill:#f0f6fc}} .dim{{fill:#7d8590}} .green{{fill:#3fb950}} .cyan{{fill:#39c5cf}} .yellow{{fill:#e3b341;font-weight:700}} .cursor{{fill:#c9d1d9}}
.title{{font-size:12px;fill:#7d8590}}
{chr(10).join(css)}
</style>
<rect width="{W}" height="{H}" rx="10" fill="#0d1117"/>
<rect x="0.5" y="0.5" width="{W - 1}" height="{H - 1}" rx="10" fill="none" stroke="#30363d"/>
<path d="M0.5 30.5H{W - 0.5}" stroke="#30363d"/>
<circle cx="20" cy="15.5" r="6" fill="#ff5f57"/><circle cx="40" cy="15.5" r="6" fill="#febc2e"/><circle cx="60" cy="15.5" r="6" fill="#28c840"/>
<text class="title" x="{W / 2}" y="20" text-anchor="middle">ecsh</text>
{chr(10).join(groups)}
</svg>
"""

with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write(svg)
print("frames:", len(frames), "size:", len(svg), "bytes", "height:", H)
