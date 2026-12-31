{% raw %}
# Eden and Switch evidence, 2026-10-31 to 2026-11-12

In date order: the first online runs on branch `online` (2026-10-31); "Merged
builds" (offline, the Deluxe rows, the card set, auto save, the online
mid-match switch, auto rematch, online auto save, the Training Modpack branch,
the overlay; 2026-10-31 and 2026-11-01); v0.1.0 to 0.2.1 (2026-11-01); the
Switch and 0.2.2 (2026-11-02); 0.2.3 (2026-11-11); the card installs of 0.2.3
(2026-11-11) and 0.2.4, and 0.2.4 in Eden (2026-11-12).

The run folders and notes named below (`/home/intpa/ssbu-cpu-pilot/eden/runs/`,
`/home/intpa/ssbu-cpu-pilot-work/`) are on the Yoga (checked 2026-11-13); the
Surface has copies of the c, d, g, k01–k02, o, r, s and w01 runs.

Two asymmetric Quickplay matches reached normal matching-frame detector ends.
This is scoped RNG-detector evidence, not complete simulation-state safety.
The state/RE limits are in [ONLINE.md](ONLINE.md).

## Build and setup

- Branch `online`, implementation based on `3cbdb44`; tests followed playbook
  `69a08c0`, final checklist review follows `cd9972d`.
- Diag NRO SHA-256: `e63b3cc3c648650d46e9777653fc8812e4d4c65e98c8e7d80d6c8123dde00f00`.
- Release NRO SHA-256: `73c2980ee55bb78dcfbcd2efa55157a3d249884fa799b97b7a887abd2631ee99`.
- Surface :76: pilot diag, detector and tile cursor. Yoga :77: detector and
  tile cursor, no pilot. Both Eden AppImages: `7b4d18629c2964380d794ac8b3d119c222309b68d91e8e706b4755caa603b2ae`.
- Fresh `oNN-s`/`oNN-y` private profiles, game content hard-linked, small
  config/save snapshots; source profiles g/b unchanged. One instance per host,
  preflight memory passed. Both selected Sephiroth using tile cursor.
- Shortest native Quickplay stock rules: 1 stock, 3:00 (the UI minimum),
  Omega form, items/FS meter off. Screenshots retained under each run's label.
- Pilot enabled at level 9 before matchmaking; no Surface gameplay input from
  the driver. Yoga used crouch/shield keepalive. No forced gameplay state.

## Runs

`o01` failed its boot precondition: rating seed `43:1500` required an existing
fighter report for PID 1. Both instances stopped, profiles restored, claim
released; `o02` retried without seeds.

In `o02`, installation logged all four inline sites `stock/near`,
`result=installed heap_allocations=0`. The pilot resolved local slot 1,
initialized native analysis phase 1→2 on stage 1, logged both RNG/d0
restorations, armed level 9, and emitted nonzero mapped input. It stayed armed
through normal end. Exact detector lines:

```text
Surface: 7142643845342 sync_end trigger=normal kind=1 frame=1493 local=1 desync_seen=0 already_ending=0 caller=0x1569718
Yoga:    7110275712525 sync_end trigger=normal kind=1 frame=1493 local=0 desync_seen=0 already_ending=0 caller=0x1569718
```

`o02`'s recorder started too late: visual review showed only results. That clip
was rejected as a gameplay demo. `o03` repeated the asymmetric setup, triggering
recording from the pilot's Ready/arm log. Native analysis initialized on stage
300; slot 1 armed level 9 and remained armed through end:

```text
Surface: 7159938282893 sync_end trigger=normal kind=1 frame=744 local=1 desync_seen=0 already_ending=0 caller=0x1569718
Yoga:    7127573676753 sync_end trigger=normal kind=1 frame=744 local=0 desync_seen=0 already_ending=0 caller=0x1569718
```

This shorter match ended before the next periodic mapped-input sample. Its
report explicitly says `detector_pass_input_unsampled`; the GIF supplies the
visual gameplay evidence. Raw and encoded first/middle/last frames were viewed:
opening positions, sword contact, then the opponent below the ledge. The clip
shows the opening attacks, not the entire match or its final result.

## Reproduce the report

The tested parser checks plugin asymmetry, normal online ends, distinct local
peers, matching frames, phase/restoration/arm ordering, input samples and no
early release. It searches both complete console logs for panic/abort/crash;
neither run had a match. It does not infer full-state synchronization.

```text
python3 -I tools/test_online_report.py
python3 -I tools/online_report.py /home/intpa/ssbu-cpu-pilot/eden/runs/o02
python3 -I tools/online_report.py /home/intpa/ssbu-cpu-pilot/eden/runs/o03 --allow-unsampled-input
```

Six parser tests pass, including missing/truncated evidence, desync, unequal
frames, duplicate sessions, premature release and unsampled short matches.
All five Rust/build gates passed: 19 plugin + 27 core tests, clippy with
warnings denied, no-default-features, release and separate diag build.
Receipts: `/home/intpa/ssbu-cpu-pilot-work/research/online-*.log`.

## Evidence and restoration

Run roots: `/home/intpa/ssbu-cpu-pilot/eden/runs/{o01,o02,o03}/`. Collected
Surface files are under `surface/` in the Yoga copy; Yoga receipts/logs are at
the root. Keep PREP/LAUNCH, `run.json`, `memory.peak`, console/plugin logs,
screenshots, recorder metadata and RESTORE receipts. All owned processes,
displays and locks stopped. Config/save snapshots and original plugin/output
sets hash-verified restored on both hosts; claims released after each run.
The bounded launchers report `interrupted`, exit 1 from deliberate cleanup,
not an application crash.

Unverified: replay A/B, live sharing collision/load-order matrix, complete
indirect-call side effects and noninterference of persistent phase/caches.
No origin is configured; the live effort/watcher gate is unavailable in this
OpenCode session. No push, tag, release or physical card write was ordered or
performed. (That was branch `online` on 2026-10-31. Since then `origin` is
Forgejo, tags `v0.1.0` to `v0.2.2` exist, and the card installs are below.) The [completed checklist](ONLINE-COMPLIANCE.md) also records the
copy/cache/disk evidence gaps. The final Git-status receipt is operator-local
`/home/intpa/ssbu-cpu-pilot-work/research/online-compliance.md`.

## Merged builds (main `41a497c` → `3267837`)

Eden on the Surface, display `:78`, a hard-linked copy of source profile `g`
(`/home/intpa/ssbu-cpu-pilot/eden/profiles/c-s`, +619 MB over `g`), Eden
commit `5a4ed955f1`. Each run: claim and release in the coordination file,
the profile restored from a baseline (five checks), `console.log` searched
(0 panic/abort/crash matches in every run). Diag NROs; ticks are the
19.2 MHz system tick from `events.log`. Raw folders:
`/home/intpa/ssbu-cpu-pilot/eden/runs/<label>/` (gitignored); per-run notes:
`/home/intpa/ssbu-cpu-pilot-work/research/eden-merged.md`.

| Run | Build (diag sha256) | What | Result |
| --- | --- | --- | --- |
| c11 | `41a497c` (`5d567cf1…`) | Training: on mid-fight, L+R+X, off, on, leave | (a)–(e) pass; (f) fail: armed ~150 s after leaving |
| c12 | `41a497c` | Deluxe rows | pass |
| c13 | `41a497c` | the card's 16 plugins + this one | pass |
| c14, c15 | `41a497c` | auto save, local Smash | fail: mode `0x02010000` refused |
| c16 | `ff01ab3` (`3a6f3ed4…`) | leave Training, re-enter | pass |
| c17 | `ff01ab3` | auto save | fail: `flow=timeout step=Cards` (splash needs A) |
| c18 | `0f4457c` (`76c018ac…`) | auto save, 3 splash presses | fail: presses during the intro |
| c19 | `3267837` (`b94d05b7…`) | auto save, up to 12 splash presses | pass (twice) |
| o14 | `ff01ab3` | online mid-match switching against vanilla | pass |

**c11 (Training, P1 vs a CPU).** Install: `result=installed
heap_allocations=0`. Mid-fight `p1=cpu level=9`: `arm level=9 … slot=0`,
growing `p1_inputs`, `hud set level=9 slot=0 panes=2`, P1 acting with no host
input and its tag reading "CPU Lv9". One L+R+X: `combo level=1`, release,
`arm level=1 rank=0`, tag "CPU Lv1". `p1=player`: `release restored=true`,
`hud restore`, the original tag back, the host stick moving P1. Armed again:
`arm level=9`. Leaving Training did not release (fixed in `ff01ab3`, c16).

**c12.** `menu=registered`; Deluxe's Plugins page shows the "CPU Pilot" group
(P1, Auto rematch, Auto save replay); ZR+Right on P1 in Training: `arm
level=9`, row "CPU", tag "CPU Lv9"; ZR+Left restored.

**c13.** Every site `stock/near`, `results_rematch=guest` (elite-rematch owns
`.147fb64`), the other plugins installed, the Training Modpack menu opens
(B + D-pad Up), `diag.txt` on/off works.

**c16.** `7262200328528 stale no_battle_frames armed_cleared=1`, 1.60 s
after the last battle frame; no armed lines through the menus; next Training:
`release restored=false old_rank=100`, `arm level=9 rank=100 old_rank=100
slot=0`, tag "CPU Lv9"; `p1=player`: `release restored=true`, `hud restore
panes=2`.

**c19 (local Smash, Final Destination, 1 stock / 1:00, P1 CPU level 9 vs a
CPU, `auto_save_replay=on`, nothing pressed at results).** All at port 0,
`mode=0x2010000`, after `epoch=begin` (7325600417180):
`press_a_splash n=1..6` at +2.95…+8.10 s, then `press_y` +8.15,
`select_yes` +8.47, `confirm` +8.66, `writing` +8.86, `close_success` +9.13,
`completed` +9.32 s; no press after `press_y`. New
`save_data/replay/replay20261031172348.bin` (41,016 B). The game rests on the
final results card. A second match in the same run gave the same sequence;
Eden's recorder caught "Replay saved. You can view it in the Vault." (frame
f0154) and `replay20261031172742.bin` (57,720 B). Both files were removed by
the restore.

**o14 (online, mid-match switching).** Surface: this plugin + detector + tile
cursor; Yoga: detector + tile cursor, no plugin (profile `c-y`). Quickplay
Solo, Sephiroth on both, 2:00 time rules (the four phases need about two
minutes). Real input on both consoles first (26 input calls each), then
mid-match `p1=cpu`: `online stage_start slot=1 stage=347 phase=1`, `online
stage=Ready phase=2 rng_restored=1 d0_restored=1`, `arm level=9 rank=100
old_rank=100 slot=1`; about 17 s later `p1=player`: `release restored=true`,
`hud restore panes=2`; then `p1=cpu`: `arm level=9 … slot=1` with no second
`stage_start`. Detectors: Surface `sync_end trigger=normal kind=1 frame=7521
local=1 desync_seen=0`, Yoga `sync_end … frame=7521 local=0 desync_seen=0`.


### Auto rematch (r01 fail, r02 pass)

Online pair as o14 (Surface: this plugin + detector + tile cursor; Yoga:
detector + tile cursor, no plugin), Quickplay 1 stock, Omega, items and FS
meter off, `p1=cpu level=9 auto_rematch=on`; the Yoga answered by hand.

- **r01, `3267837` (`b94d05b7…`):** both matches logged `flow=timeout
  step=Rematch` about 8.5 s after `epoch=begin`; the pop-up came about 15 s
  after the match, so it went unanswered. Detectors: `desync_seen=0` at the
  same frame on both (511, 988). Fixed in `582f5c2` (2400-frame wait).
- **r02, `582f5c2` (`fe5bf7f0…`), pass.** Match 1 (Yoga Yes): `rematch=press_a
  step=Rematch` at +22.34 s, `rematch=accepted step=Answer` 16 ms later; a new
  detector session started on both 39.3 s after match 1 and the rematch played
  (the pilot armed again, `arm level=9 … slot=1`). Match 2 (Yoga No): the
  plugin pressed Yes (`rematch=press_a`, `rematch=accepted` at +22.25 s); the
  Yoga returned to the character select, while the Surface stayed on the
  rematch "Waiting…" screen for the 3.5 min observed, with no error dialog. r01
  showed the same with the roles swapped (the vanilla Yoga, having said Yes,
  waited after the Surface had left), which points at Eden's LAN stand-in
  rather than the plugin; not proven. Detectors: match 1 `sync_end … frame=631
  … desync_seen=0` and match 2 `frame=1055 … desync_seen=0` on both consoles;
  no third session; 0 panic/abort/crash and 0 `2306-` on both hosts. Match 2's
  `epoch=begin` line still showed match 1's pop-up record; it did not cause a
  press (the step acts only on a pop-up parsed in its own epoch).

### Online auto save replay (s02 fail, s03 and s04 pass), 2026-11-01

Online pair as r02 (Surface `:78`: this plugin's diag build + detector `95e7def9…` +
tile cursor `b8313ca2…`, profile `c-s`; Yoga `:77`: detector + tile cursor, no plugin,
profile `c-y`), rating runtime, Quickplay Solo, Sephiroth on both, 1 stock, Omega,
items and FS meter off. Branch `online-save`. Timelines:
`python3 -I tools/results_timeline.py runs/<label>/surface/outputs/sdmc/ultimate/ssbu-cpu-pilot/events.log`.

- **s02, diag `eb34d9a2…` (`be1838f` + cards lines), fail.** P1 the player,
  Auto save on, Auto rematch off: `epoch=begin`, then `flow=timeout step=Cards` at
  +21.02 s and no `cards=sample` line, so the cards hook never ran. Frames: winner
  splash with a countdown (14 → 0), then "Rematch?" (first seen at about +22.6 s),
  then the character select, with no cards screen and no press. Replays 5 → 5. The second match never
  matched (the Surface sat on the character select after the repick), so the run
  was aborted and released. Detector: `sync_end … desync_seen=0` on both.
- **s03 and s04, diag `4a44ebf4…` (online splash A), pass.** One character-select
  start, then the rematch:
  - Match 1, P1 CPU, both rows on, Yoga Yes. `save=press_a_splash n=1..6` on port 0
    from +1.9 s, then `cards=sample n=1 route=1 offered=1 … phase=2 pending=2 …
    ready=1 … ports=-1,0` at +7.2 s (s03) / +7.1 s (s04). Then `press_y`,
    `select_yes`, `confirm`, `writing`, `close_success` and `save=completed …
    status=5` at +8.31 / +8.21 s, then `rematch=press_a` at +22.21 / +22.10 s and
    `rematch=accepted` 0.02 s later. The rematch played on both consoles.
  - Match 2 (the rematch), P1 the player with keepalive input, Auto rematch off,
    Yoga No: the same splash and save tokens, `save=completed … status=5` at
    +7.96 / +8.05 s, no rematch line, and no third session within 60 s.
  - Every epoch: `save=ok` from the timeline script. New replays on the Surface:
    s03 `replay202611185320.bin` (34,944 B) and `replay202611185420.bin`
    (30,224 B); s04 `replay20261119145.bin` (33,504 B) and
    `replay20261119250.bin` (33,464 B). Each run's count went 5 → 6 → 7; the
    copies are in `runs/<label>/surface/save-after/`. In s03 the Surface keepalive
    did not stop at its `sync_end` (a run-script error) and kept tapping through
    match 2's results. s04 reran both matches with that fixed: `{"steps": 35,
    "errors": 0, "reason": "stop"}`.
  - Frames (s03, `burst/*-s-1.png`): after the A, the online result cards
    ("Gold Earned 60", a 15 s countdown), "Save a replay of this battle?" with Yes
    selected, then the cards with the GSP change, and "Rematch?" when the cards'
    countdown ended.
  - Detectors: s03 `sync_end trigger=normal kind=1 frame=1514 … desync_seen=0`
    and `frame=1339 … desync_seen=0`; s04 `frame=1475` and `frame=1497`, all on
    both consoles at the same frame.

All three runs: claim and release in the coordination file; both profiles
restored (8/8 checks); 0 panic/abort/crash and 0 `2306-` in both `console.log`s;
`run.json` and `memory.peak` kept.

### Training Modpack branch using this library (k01, k02)

Fork branch `cpu-pilot-lib` at `c840b20` (`ssbu-cpu-pilot-core` rev `0162eed`,
`--features enhancements-alpha`, NRO sha256 `18db25e2…596e`), on the Surface
with `libnro_hook.nro`, `libparam_hook.nro` and the tile cursor; the fork's
`[CpuPilot]` lines are in `sd:/ultimate/TrainingModpack/practice-diagnostics.log`.

- **k01, the fork alone, pass.** `[CpuPilot] offline_probe_ready` at boot; the
  modpack menu's Misc tab, "P1 CPU Control" On and level 9: `menu_control
  event=armed level=9 rank=100 … slot: 0 …`; P1 acted with no host input (the
  opponent from 67.4% to 86.3% in 5 s); Off: `menu_control event=menu_off …
  rank_restore_attempted=Some(true)`, and the host stick reached P1 again.
- **k02, the fork with this plugin (`582f5c2`), pass.** The fork logged
  `[CpuPilot] standalone_pilot_present ssbu_cpu_pilot_state_v1=0x871398450;
  fork pilot hooks not installed` and no `offline_probe_ready`; this plugin:
  `result=installed heap_allocations=0 menu=host_missing`. The fork's menu On
  drove nothing (P1 idle, no fork line in 10 s); `p1=cpu` here: `arm level=9
  rank=100 old_rank=100 slot=0`, "CPU Lv9" on the tag, P1 fighting; `p1=player`:
  `release restored=true`, the host stick moving P1.

Both runs: 0 panic/abort/crash in `console.log`.

The same branch on the v0.2.1 library (2026-11-01): `cpu-pilot-lib` at
`d84b9a8` pins `ssbu-cpu-pilot-core` to tag `v0.2.1` (0.1.1, `8b03e3b`). The
modules the fork uses (`native`, `level`, `pad`) are unchanged since `0162eed`.
`training_mod_consts` 211 tests pass; `--features enhancements-alpha` release
build and skyline clippy: 0 warnings, NRO `606d59d9…` (4,190,208 B). On the Ally,
with the saved menu "P1 CPU Control" On and level 9 (written with the fork's own
types and parsed back by its loader), no menu navigation:

- **k03, the fork alone, pass:** `[CpuPilot] offline_probe_ready` at boot;
  entering Training, `menu_control event=armed level=9 rank=100 …
  scope: OfflineTraining … slot: 0`; P1 attacked with no host input (R.O.B. 0 →
  2.5% in 6 s).
- **k04, the fork with this plugin's 0.2.1 release and Online Deluxe 0.10.1,
  pass:** the fork logged `standalone_pilot_present …; fork pilot hooks not
  installed` and never armed, its menu On notwithstanding; Deluxe's CPU Pilot
  page `Player` → ZR+Right `CPU (L3)`, tag `CPU Lv3`, P1 fought alone (Daisy 0 →
  12.9%); ZR+Left: `Player`, tag `intpater`.

Both: no panic/abort/crash event in `eden_log.txt` (2,177 and 5,064 lines; the
one match is the setting name), the Ally's run folders deleted (the evidence
copies are in `runs/k03`, `runs/k04`), RELEASED.

### smash-gamepad-overlay reading this plugin's state (g01–g04)

The overlay's bridge reads `ssbu_cpu_pilot_state_v1` and, while `armed_level`
is non-zero, draws the CPU's last input instead of the physical pad. Surface
`:78`, Training, this plugin's diag `582f5c2` (`fe5bf7f0…`), ARCropolis, the
overlay's `layout.arc` and default `config.json`, the host pad idle while the
CPU drove P1.

- **g01, overlay `232006b`, its own draw hook, pass:** host input lit ZR, A
  and the stick; `p1=cpu`: `arm level=9 … slot=0`, "CPU Lv9", the overlay's
  stick and A/B followed the CPU over a 29-frame burst; `p1=player`:
  `release restored=true`, the overlay followed the host pad again.
- **g02, the same with the Training Modpack (its non-draw path), pass**, with
  one defect in both: X lit in every CPU frame, because the pilot's input
  carries the tap-jump flag at rest and the bridge mapped it to X.
- **g03, the overlay's text fallback (no layout), partial:** the text line
  follows the CPU, but that fallback writes P1's `set_txt_00`, the pane that
  carries this plugin's "CPU Lv9" tag, so the tag does not show in that mode.
- **g04, overlay `e4bd87d` (tap-jump flag no longer mapped), pass:** X lit in
  2 of 29 CPU frames, when the CPU jumped.

All four: 0 panic/abort/crash in `console.log`. The overlay's `v0.2.0`
(`a00d41b`) differs from `e4bd87d` only in README, version and `Cargo.lock`.

### v0.1.0 release on the 2026-11-01 card set (v03) and the README GIF (m01)

2026-11-01, the Ally (Windows 11, AMD Radeon iGPU), Eden-GIF `b3e672c4`
(`5a4ed955f1`), `eden.exe` sha256 `d455ae54…936a`, an isolated portable run
folder per label (the shared Eden user folder unchanged), the v0.1.0 release
NRO `24184fe3…`. Release builds write only their install line, so the checks
below come from game frames (Eden's recorder; `ui.screenshot` returns black for
the Vulkan surface on that host).

- **v03, pass:** the 16 NROs installed on the Switch (hashes equal to the
  install receipt), the card's Deluxe `config.ini`, plus the tile cursor. Every
  plugin installed: this plugin `plugin=ssbu-cpu-pilot/0.1.0 level=3 …
  results_rematch=guest … result=installed heap_allocations=0 menu=registered
  menu_allocations=38`, elite-rematch, quiet-elite-switch and gsp-visualizer
  `result=installed heap_allocations=0`, the desync detector, Deluxe
  `build=0.9.0-…`, the overlay `c38-b11-a00d41b`, ARCropolis 4.1.1, the
  Training Modpack. The card's Deluxe INI hides the Plugins page
  (`hide_pages=plugins,own_pages,performance`); Window Options, PluginsPage →
  Shown, then the Plugins page lists `CPU Pilot`. P1 → CPU: row `CPU`, tag
  `CPU Lv3` (the default level), P1 fought with no host input (Lucina 0 →
  20.8%), the overlay (v0.2.0) lit the CPU's buttons. P1 → Player: tag back,
  the host stick moved P1. L+R+X: `CPU Lv4` after one press, `CPU Lv9` after
  six; the level stayed over Player → CPU. Quit Training clean. `eden_log.txt`
  15,159 lines, no panic/abort/crash event (one match is the setting name
  `cpuopt_ignore_memory_aborts`); memory peak 6,208,217,088 B.
- **m01, the README GIF:** this plugin, Deluxe and imgui_smash from the card,
  the tile cursor. From the recorder's start: L+R+Down at 0.5 s and 1.3 s (the
  Plugins page, P1 `Player`), ZR+Right at 2.5 s (P1 `CPU`, tag `CPU Lv9` from
  about 2.6 s; the level was set with L+R+X before recording), L+R+Down at 4.3 s
  and 4.9 s (menu hidden), then P1 fought alone (Jigglypuff 0 → 19.2%). The
  Deluxe chord also reaches the game, so P1 dodges while the menu opens. Eden's
  own GIF (take 2), 1280×720, 95 frames at 10 fps with none dropped, 13.71 MB,
  sha256 `70f7bb4d…894f`; a 960-wide take of the same schedule was 8.03 MB but
  the menu text was too small to read.

### 0.2.0: the CPU Pilot page with Online Deluxe 0.10.0 (w01, p01, m02, m03)

2026-11-01, Online Deluxe 0.10.0 `a070b1a7…` (one Window Options row per plugin
page). Surface :78 for w01, the Ally (as above) for the rest. Evidence in
`/home/intpa/ssbu-cpu-pilot/eden/runs/{w01,p01,m02,m03}/`.

- **w01, pass (release `0830f3fc…`, `17f7033`):** the card set with both new
  builds. The card's Deluxe INI (`hide_pages=plugins,own_pages,performance`)
  showed one Hidden row per page: `Stages + Counterpick` (the card's
  elite_stages_counterpick, id `stages_counterpick`) and `CPU Pilot`. CPU Pilot
  → Shown: Deluxe wrote `hide_pages=plugins,performance` and
  `hide_plugin_pages=stages_counterpick`; the cycle became Settings → CPU Pilot
  → Window Options. ZR+Right: tag `CPU Lv3`, Ness 10.0 → 138.4% with the host
  idle; ZR+Left: the player again.
- **p01, pass (diag `6e381a59…`, `17f7033`, and a test plugin with two
  pages):** each page shown and hidden on its own, hidden pages skipped by the
  cycle, Up/Down wrapping through the rows, the setting kept after a restart.
  Mid-match, P1 handed over and back from the page (`arm level=3 … slot=0`,
  `release restored=true`). Auto save with P1 the player ran through
  `save=completed step=Close status=5` and a new replay file. With P1 set to CPU
  the host drove the menus (tile cursor `step screen=css`); no `arm` outside
  battle.
- **m02, the README media (release `49efcc06…`, `be1838f`):** see
  [media/README.md](media/README.md).
- **m03, pass (release `e996e923…`, the 0.2.0 code):** the card's 16 NROs as
  installed at 13:57Z (Deluxe 0.10.0) with this build in place of 0.1.0, the
  tile cursor, and the card's Deluxe INI with the two lines above. Install
  `plugin=ssbu-cpu-pilot/0.2.0 … result=installed heap_allocations=0
  menu=registered`, Deluxe `build=0.10.0-89e9b473db22-1793530551`. In Training:
  Settings → CPU Pilot (`P1 Player`); ZR+Right: `P1 CPU`, tag `CPU Lv9`;
  Window Options listed `CPU Pilot Shown` and `Stages + Count…` Hidden (the
  long label is clipped by the row's label column); P1 fought alone (Ness 0 →
  5.6%). `eden_log.txt` 5,464 lines, no panic/abort/crash event (the one match
  is the setting name).

### 0.2.1: the P1 row's level and L+R+X (m04, m05)

2026-11-01, the Ally, Online Deluxe 0.10.1 `a8dcda24…` (L+R+X on a plugin row
requests its current choice; the label column fits), the card's 16 NROs with
both builds in place, the tile cursor, and the card's Deluxe INI. Evidence in
`/home/intpa/ssbu-cpu-pilot/eden/runs/{m04,m05}/`.

- **m04, pass (diag `c3d2e0bc…`, `502b6e2`), in Training with the window
  open:** ZR+Right showed `CPU (L3)` (`arm level=3`), and two L+R+X presses
  showed `CPU (L4)` and `CPU (L5)` with exactly two pad steps logged
  (`combo level=4`, `combo level=5`): Deluxe's request for the same press did
  not step it again. Window Options showed `Stages + Counterpick` whole. One
  ZR+Left: `Player` (`release restored=true`); ZR+Right again armed at level 5.
  The game's Training menu (Plus) did not stop battle input mapping (no
  `stale` line), so the next L+R+X stepped through the pad (`combo level=6`,
  `config.ini` `level=6`).
- **m05, pass (release `e3033426…`, `502b6e2`):** on the main menu after boot,
  with no battle running (P1's pad path cannot act there), the page went
  `Player` → ZR+Right `CPU (L3)` → L+R+X `CPU (L4)` → L+R+X `CPU (L5)` →
  ZR+Left `Player`, and `config.ini` kept `level=5`: one step per press through
  Deluxe's request alone. Then in Training (README GIF): ZR+Right `CPU (L5)`,
  L+R+X `CPU (L6)` and `CPU (L7)` with the HUD tag following (`CPU Lv5` →
  `CPU Lv7`), Window Options, and P1 fought alone (Steve 0 → 10%). Right after
  a level change the game briefly shows P1's own name tag: the level is applied
  by handing P1 back and arming again, as in 0.1.0.
- Both: `eden_log.txt` 5,800 and 5,657 lines, no panic/abort/crash event (the
  one match is the setting name); the Ally's run folders deleted (the
  evidence copies are in `runs/m04`, `runs/m05`), RELEASED.

**Not yet run in Eden:** a replay A/B with the detector.

## On a Switch (2026-11-02)

The card, read over DBI after the operator's play session (Quickplay on
Nintendo's servers): 16 plugins, among them this plugin 0.2.1 `e3033426…`,
Online Deluxe 0.10.1 `a8dcda24…` and the Training Modpack `f22f192b…`.

- Every boot: `plugin=ssbu-cpu-pilot/0.2.1 … fim_valid=stock/near
  fim_exit=stock/near hud=stock/near … result=installed heap_allocations=0
  menu=registered menu_allocations=58`. The Training Modpack:
  `[CpuPilot] standalone_pilot_present …; fork pilot hooks not installed`.
- P1 → CPU mid-battle did nothing (no freeze or crash); `config.ini` kept a
  stepped level (`level=1`). The scene values (the Training Modpack's lines,
  Deluxe's stage-load records): Elite Smash, mode `0x07010400`, waiting
  practice at melee `0x0d`, six battles at melee `0x10`. 0.2.1 admitted only
  Eden's Quickplay battle (melee `0x0e`, mode `0x07010101`), so it never armed.
  0.2.2 admits Quickplay and Elite battles at either melee, and keeps
  local-wireless battles out of the offline path ([ONLINE.md](ONLINE.md)).

### 0.2.2 in Eden (h01–h03), 2026-11-02

The Ally, the card's 16 plugins as read that day (Training Modpack
`f22f192b…`, Deluxe 0.10.1, the card's Deluxe and pilot `config.ini`: level 1)
with this plugin in place of 0.2.1, plus the tile cursor; Training. Evidence
in `/home/intpa/ssbu-cpu-pilot/eden/runs/{h01,h02,h03}/`.

- **h01 (diag `a9e44e87…`, `dc8c727`) and h03 (diag `bf030ea4…`,
  `2f8e915`), pass:** ZR+Right on the page: `gate ready armed=0`, `arm level=1
  rank=0 old_rank=100 slot=0`; ZR+Left: `release restored=true old_rank=100`.
- **h02 (release `ed8f308f…`, `2f8e915`), pass:** `plugin=ssbu-cpu-pilot/0.2.2
  … result=installed heap_allocations=0 menu=registered`; ZR+Right: HUD tag
  `CPU Lv1`, P1 fought with the controller idle (Piranha Plant 0 → 40.2%);
  ZR+Left: the player's own tag back.
- All three: `eden_log.txt` 5,399–5,497 lines, no `Unmapped` line, no
  panic/abort/crash event (the one match is the setting name).
- **The card:** release v0.2.2 (`ed8f308f…`, a clean build of the tag
  identical to h02's) replaced 0.2.1 at 13:27Z over DBI with the playbook's
  `upgrade2-mtp.py` (`installed_verified`, rollback copy on the card); read
  back separately: pilot `ed8f308f…`, Deluxe `a8dcda24…`.
- **On the Switch, later that day:** the operator reported that P1 → CPU
  worked in an Elite Smash match with this build. Its event log has not been
  read back; a regular (non-Elite) Quickplay match has not run on the Switch.

## 0.2.3: the Quickplay waiting-room practice (pp1, pp2), 2026-11-11

Branch `patch/lobby-practice-drive`, code `a725c27`: diag `7117e649…`, release
`98849884…`. Eden-GIF `d9594758b629-…-svc-x8-x17` (`7d5de744…`), 0.5x, LAN
online with TLS off. Instance b: this build, TrainingRooms (diag), Online
Deluxe 0.10.4 (`70a2931e…`, the card's NRO; its INI shows the CPU Pilot page),
`libnro_hook`, `libparam_hook`, the desync detector and the tile cursor;
instance a (pp1 only): the detector and the tile cursor. b waits alone in
Quickplay's waiting area; the pad sends nothing while the pilot drives.
Runner receipts and logs: `smash-training-lobby/artifacts/phase23/pilot-patch/eden/<label>/`
(operator-local). The lines below come from

```text
python3 -I tools/lobby_report.py <b pilot events.log> <b detector events.log> <a detector events.log>
python3 -I tools/test_lobby_report.py
```

- **pp1 (the Yoga, a pair; TrainingRooms `d3eeac81`), 16/16 rows pass:**
  - In the practice: `scene scope=WaitingPractice slot=0`; the CPU Pilot
    page (L+R+Down three times, ZR+Right) sets `p1=cpu`; `arm level=3
    rank=21 old_rank=100 slot=0`. P1 then fought on its own (the partner
    went from 12.0 % to 46.5 % and was KO'd); `p1_inputs` stayed at 58.3–62.5
    calls/s with 6 of 14 samples non-zero. The practice shows no HUD tag.
  - TrainingRooms' Record chord while it drives: `record_refused` and "P1 is
    controlled by an AI: recording is off"; no capture started.
  - TrainingRooms' lobby speeds x1, 1/2, 1/4 and back: the pilot's entry
    (`0x1751ce8`) ran 1.00–1.06 times per vsync on slot 0 only, with no
    release.
  - A match found while it drives (a readied): on the first battle frame
    `scene scope=Online1v1 slot=0`, `handover from=WaitingPractice
    to=Online1v1`, `release restored=false old_rank=100`; then `online
    stage_start slot=0 stage=347 phase=1`, `online stage=Ready phase=2
    rng_restored=1 d0_restored=1` and `arm level=3 … slot=0` 8.1 s later, tag
    `CPU Lv3`. The pilot drove to the match's normal end (58.5–62.3 calls/s,
    7 of 12 samples non-zero, no release). Detectors: `sync_end trigger=normal kind=1 frame=7521 local=0
    desync_seen=0` on b and `… frame=7521 local=1 desync_seen=0` on a.
  - Back in the practice after the match: `scene scope=WaitingPractice
    slot=0`, `arm level=3 … slot=0`. The page back to `Player`: `release
    restored=true old_rank=100`, then Record captured (`recording=1`, then
    `recording=0`).
  - Both consoles: `trace.unmapped_access` total 0, and no panic, abort,
    crash or Unmapped in `console.log`.
- **pp2 (the Surface, one instance; TrainingRooms `eca14e4b` with its lobby
  2/3 and the world-only x1.5 pass), 14/14 rows pass** (four runner calls on
  the one boot; the earlier misses were the rows' own: a per-vsync measure on
  a game running at 12–55 fps there, a start gate on TrainingRooms' rotating
  log, its log lagging the speed step). Per window (6 s), the pilot's entry
  against the practice's own update (`main+0x151b150`) and P1's mapped input
  right after the pilot's write (`main+0x1751cf0`, the u64 at x19):

  ```text
  python3 -I tools/trace_rate.py <b trace.jsonl>
  python3 -I tools/test_trace_rate.py
  ```

  - All 32 windows: exactly **1.000 entry per practice update**, slot 0
    only, at 2/3, 1/2, 1/4, x1 and x1.5 (six x1.5 windows, among them a
    30 s hold while it drives); the x1.5 pass does not add input mappings.
  - With the pilot driving, P1's mapped input was active in 30–74 % of the
    updates of each of the 21 windows that sampled it; in the one window after
    the page set P1 back to `Player` (pad idle), in 0 of 345.
  - Arm, Record refused, Player again (`release restored=true`) and Record
    capturing: as in pp1. A one-second Eden stall there cleared the armed
    state (`stale no_battle_frames`), and the next practice frame released on
    the same live objects and armed again (`release restored=true`, `arm …
    slot=0`). `trace.unmapped_access` 0; no panic, abort, crash or Unmapped.

## The card, 0.2.3 and 0.2.4 (2026-11-11 and 2026-11-12)

Added 2026-11-13 from the card receipts (hekate UMS, the playbook's
`upgrade2-ums.py`, on the operator's order) in
`smash-training-lobby/artifacts/` (operator-local):

- **0.2.3** (release `98849884…`, code `a725c27`) replaced 0.2.2 (`ed8f308f…`)
  at 2026-11-11 22:02Z: `card-install-rc8-pilot-0.2.3-r2` (`installed_verified`,
  then `verified_in_place`; the first attempt, `card-install-rc8-pilot-0.2.3`,
  rolled back and verified).
- **0.2.4** (release `abd305e6…`, `main` `d319f96`) replaced 0.2.3 at
  2026-11-12 01:11Z: `card-install-rc9/3-pilot` (`installed_verified`, then
  `verified_in_place`). Every later card receipt, up to
  `card-install-detector-0.5.1` (2026-11-12), still lists `abd305e6…`.

**Hardware tested:** The release ran on a Nintendo Switch across four boots in an 8.5-hour session on December 5, 2026, with no crash or hang.

## 0.2.4 in Eden (rc9-fu-01950601), 2026-11-12

The XPS, Eden-GIF `d9594758b629-…-svc-x8-x17` (`7d5de744…`), the 19 NROs of the
rc.9 card set (TrainingRooms `01950601` as its diag build; among them Online
Deluxe 0.10.5 `c37ee0ff…` and this plugin's release `abd305e6…`) plus the tile
cursor; Training. Row
`rc9-pilot-c8` (TrainingRooms' rc.9 ship rows, `rc9-chords/rc9_pilot.py`),
01:01:57Z–01:02:47Z, PASS. Receipt:
`/home/intpa/eden-runs/rc9-fu-01950601/out/rc9-pilot-c8/rc9-c8.json` on the XPS.

- Install: `plugin=ssbu-cpu-pilot/0.2.4 level=3 … result=installed
  heap_allocations=0 menu=registered menu_allocations=58 deluxe_overlay=found`.
- P1 set to CPU at level 3 on the CPU Pilot page, then one L+R+X in each
  window state, read back from the pilot's `config.ini`: on the P1 row 3 → 4
  (one step), on Window Options 4 → 4 (no step), with the window hidden 4 → 5
  (one step, from the pad). Then the level was stepped back to 3 and P1 set to
  `Player`.
- The boot's 14 rows all passed. A Performance page was not reached (the
  card's Deluxe INI hides it); the host tests cover it.

## Local Wireless stock rooms · 2026-12-13

Repository: intpa/ssbu-cpu-pilot
Commit: 04bfe74b1d1dd31bd944f6dbfc35cab4ce1e64e5

The two workspace test binaries passed 107 tests on XPS. The core crate recorded
these results in the release gate test log.

| Test | Result |
| --- | --- |
| `online::tests::local_wireless_caller_is_station_owned` | PASS |
| `online::tests::local_wireless_uses_network_route` | PASS |

Release run `pilot-lw-stock-01` used guest-only, host-only and both-seat pilots
in stock rooms. Both peers reported `desync_seen=0` and the same peer end frame
in each match (3086, 1011, 3482). Both result cards agreed and the guest left
after each match. [Match results and gameplay clip](ONLINE.md#local-wireless-on-1305).

## 0.2.7 and 0.2.8 · 2026-12-18 and 2026-12-19

0.2.7 (`c57de35`, NRO sha256 `622c185d…4349`) ran on the Switch seat of the Smash Switch Connect hardware rows. In run R287 (2026-12-19) it drove the Switch player's Bowser at CPU level 9 in an OpenSmash Online private-lobby Quickplay match to Results, with no combat pad input from the Switch. The PC seat was stock OpenSmash 0.6.3 played by host input.

0.2.8's change (`e6d0b36`) applies only to translated PC hosts. Run R317 (2026-12-19, PC client in bridge-offline mode against an Eden seat on the mock OpenSmash service, book FOURTH) issued `pilot cpu 3` at Main before any battle. It returned `result=ok mode=cpu level=3`; 0.2.7 returns `pilot_not_ready` there. The PC seat then went straight into a two-player arena battle. Without re-issuing the command it read `mode=cpu level=3 armed_level=3 reason=driving` at 14:55:09Z and 14:55:25Z, with the last input changing, and the fighter moved on screen. The seat's own button presses had ended at 14:54:56Z, before both reads.

## 0.2.9 and 0.2.10 · 2026-12-21

0.2.9 (`516cc55`) ran on a translated OpenSmash PC client (seat official-seat2) in public Quickplay in run R537. In a native one-opponent match it stayed armed (`reason=driving`) from GO to Results. In a four-fighter match it was armed for about 9 seconds. It then let go at frame 162566, after another player's fighter turned into a computer player at frame 162440. 0.2.10 fixes that release and stands down beside a native CPU (`native_cpu`).

0.2.10 (`ce24756`, NRO sha256 `15ff8946…6480`) ran on the same PC seat in run R549 (2026-12-21, 08:30–09:29Z, public Quickplay, rollback off). Ten matches paired: eight against one opponent and two with three players. All ten reached GO and ended on a normal Results screen. The pilot read `armed_level=3 reason=driving` in every match. The inactivity fallback never had to press a button. No other player's fighter turned into a computer player in these matches, so the `native_cpu` stand-down was not exercised live. Its cases are covered by host tests. In run R544 the seat also armed for the next match after Results, both when it accepted the rematch prompt and when it declined it.

## Ice Climbers in Quickplay (2026-12-30, 0.2.13 development, code 56a81c45)

Two muted Eden seats on one host, Quickplay in our own private lobby with Smash
Switch Connect 2de72f4, time rule 2:00, items on, both sides driven at level 3.
Release NRO `c9a1c2dd56d91387fe981c9f9ea8e2f1335ac8af271fe4c30db2c5e856bd5ad3`,
90,112 B. The Bridge logged both entries on every frame and read the pilot
every two seconds.

| Match | Pilot in the fight | Equal states on both seats | Results |
| --- | --- | --- | --- |
| Ice Climbers against King K. Rool | `armed_level=3 reason=driving` on both from GO to the end | 7,676, no difference | 1 Ice Climbers, 2 King K. Rool on both |
| Duck Hunt against King K. Rool | the same | 7,606, no difference | not compared |

`ai_not_ready` appeared for a few seconds at a time in both matches and
`driving` followed. During loading both seats read `native_cpu` for one or two
reads, probably left from the waiting practice. The place, damage and status of Nana were not
logged. Not tested: Local Wireless with Ice Climbers, three or four fighters,
Ice Climbers on both sides, a Switch, and OpenSmash.

## Player number changes and Ice Climbers (2026-12-30, code 75d00be2)

Two muted Eden seats on one host, one boot each, in our own private lobby with
Smash Switch Connect 2de72f4. Both sides at level 3, release NRO
`9fc82cdb0b3f94e69a7e13c3b10b0d82dff5363922f8ba24a0e6c37524c77720`. The state
and slot of the pilot were read about every six frames. Frames are from the
first driven read to the end of the fight. The rest of each fight read
`ai_not_ready`, at most 79 frames at a time.

| Match, in this order | Seat A: slot, frames driven | Seat B: slot, frames driven | Equal states |
| --- | --- | --- | --- |
| Quickplay, A Ice Climbers, B King K. Rool | 0, 6,971 of 7,212 | 1, 6,925 of 7,205 | 7,524 |
| Arena, match 1 | 1, 8,778 of 9,009 | 0, 8,828 of 9,018 | 9,414 |
| Same arena, match 3 | 1, 8,800 of 9,040 | 0, 8,744 of 9,047 | 9,422 |
| Quickplay, connection ended after about 20 s | 0, 1,828 of 1,858 | 1, 1,214 of 1,254 | not compared |
| New arena | 1, 8,674 of 9,034 | 0, 8,757 of 9,040 | 10,097 with sudden death |
| Its sudden death | 1, 515 of 515 | 0, 515 of 515 | in the row above |

No state differed between the seats. `local_pads` never appeared. Match 2 of the
first arena ended normally on both seats, but its pilot reads were overwritten:
no claim is made for it. The desync detector ended every other completed match, and that one,
at the same frame on both seats with no fault. After the
Quickplay match that lost its connection, seat A still held slot 0 and the
same scene until the next arena loaded on slot 1. After the connection ended,
seat A read `native_cpu` for 1,863 frames: the game played the missing player,
so the pilot stood down until the match closed.

Not tested: an official or OpenSmash server, a Switch, 0.2.12 in the same
order, Local Wireless with Ice Climbers, Ice Climbers on both sides, more than
two fighters.

{% endraw %}
