# ssbu-cpu-pilot

A Skyline plugin for Super Smash Bros. Ultimate 13.0.5 that hands P1 to the
game's own CPU and back, at any time: step away mid-match, or let a CPU play
your side while you test a mod. It can also answer the online "Rematch?"
pop-up and save replays for you, offline and online.

<video src="https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/media/blob/6e34f2beed507212e63e92ecfb36107998ca4957" aria-label="Online Deluxe&#x27;s CPU Pilot page: P1 switched from Player to CPU (L3), L+R+X steps it to L4 and L5, then the CPU fights on its own" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/cpu-pilot-page.mp4)

*Eden, 2026-11-28, Training, Mario against a CPU Link (run
`filmx1-b2-yoga-2`): L+R+Down twice to the CPU Pilot page, ZR+Right sets P1
to `CPU (L3)`, L+R+X twice steps it to `CPU (L5)` (HUD tag `CPU Lv5`), Window
Options, then the window closes and the CPU fights with the controller idle.
ssbu-cpu-pilot 0.2.4 (release `abd305e6`), 60 frames per second. The window
is Online Deluxe's, here the test card's build `39dc8b8c` (0.10.9, not
released). The bar at the top and the small pad at the bottom are two of the
card's other plugins, TrainingRooms and the gamepad overlay.*

**Status:** 0.2.13 also plays in online matches with Ice Climbers and when your player number changes after a lost connection ([changelog](CHANGELOG.md)); both were tested in the Eden emulator, not yet on a Switch. 0.2.13 itself drove the Switch player's fighter in three Local Wireless matches of two on December 31, 2026. 0.2.12 plays in Local Wireless rooms of up to eight fighters. **Hardware tested:** Version 0.2.12 drove the Switch player's fighter in two Local Wireless matches on December 29, 2026, one with three and one with four fighters, against Eden on Windows, Linux and Android; in the match of four it kept playing after two other fighters were knocked out. Five to eight fighters in one match are not tested yet. 0.2.11 is 0.2.10 with a memory fix. 0.2.10 drives online fights with two to four players, keeps driving when another player leaves, and stands down beside a native CPU. On the OpenSmash PC client it drove the player's fighter in all 10 public Quickplay matches of run R549 on December 21, 2026, including two three-player matches. Version 0.2.7 drove the Switch player's fighter in an OpenSmash Online Quickplay match to Results on December 19, 2026; 0.2.8 changes only the PC path. Version 0.2.4 ran on a Nintendo Switch across four boots in an 8.5-hour session on December 5, 2026, with no crash or hang.

The Local Wireless implementation passed five two-player Eden matches. Version 0.2.4 passed its Eden check on November 12. The operator also reported 0.2.2 driving P1 in an Elite Smash match on November 2. [Results](docs/EDEN-RESULTS.md).

## Use

Press **L+R+Down** until Online Deluxe shows the **CPU Pilot** page, then
**ZR+Right/Left** on a row:

![The CPU Pilot page: P1 CPU (L6), Auto rematch Off, Auto save replay Off](docs/media/cpu-pilot-page-crop.png)

| Row | |
| --- | --- |
| P1 | `Player`, or `CPU (L1)` … `CPU (L9)`. ZR+Right/Left switches between you and the CPU in one press and keeps the level. |
| Auto rematch | Answers Yes to the online "Rematch?" pop-up. |
| Auto save replay | Saves the replay at the results screen, offline and online (then answers "Rematch?" if Auto rematch is on). |

- **Where the CPU plays P1:** Training, offline matches, Quickplay and Elite
  Smash battles, and (since 0.2.3) the practice in Quickplay's waiting room.
  When a match is found there, the CPU keeps P1 in the match. In a Local
  Wireless battle of two to eight fighters (since 0.2.12; before, two only),
  the P1 setting controls your own fighter, including P2 when you join as the
  guest. You select the fighter and ready up as usual.
  [Watch the guest pilot play](docs/ONLINE.md#local-wireless-on-1305). Menus stay yours. P1 wears the HUD tag `CPU Lv<n>`
  (the waiting-room practice shows no tag).
- **Level:** **L+R+X** steps it 1 → 9 → 1 while the CPU plays P1. It starts at
  3 and is saved. Press it on the P1 row (Online Deluxe 0.10.1 or later) or on
  P1's controller during a match. With Deluxe 0.10.5 or later (0.2.4), L+R+X
  belongs to Deluxe's window while it shows a page with rows: on the P1 row it
  steps the level once, on other rows it leaves the level alone.
- After a reboot P1 is you again.
- The Auto rows don't depend on the P1 row. Auto save replay was tested with
  P1 as you and as the CPU, Auto rematch with the CPU on P1.

If the page is not in the cycle, show it on Deluxe's last page, Window
Options (Deluxe 0.10.0 or later):

![Window Options: the CPU Pilot row set to Shown](docs/media/window-options-crop.png)

## Install

CPU Pilot v0.2.5 supports both host and guest fighters in Local Wireless matches on Smash 13.0.5. It works alongside TrainingRooms in either load order and logs `local_wireless=driven` once per match when it first writes fighter input.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [23.5.0](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [1.12.2](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up after failed module loads. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the logging queue during simultaneous writes. |
| Online Deluxe (for menu controls) | [0.10.5 or later](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/latest) | — | — |

### Copy to the SD card

1. Close Smash. Download [libssbu_cpu_pilot.nro](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/releases/download/v0.2.13/libssbu_cpu_pilot.nro).
2. Copy it to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libssbu_cpu_pilot.nro`. Create missing folders, then restart Smash.

Keep `SHA256SUMS.txt` and `manifest.json` on your computer for file verification.

**Update:** Replace the old NRO at that path. Keep `sd:/ultimate/ssbu-cpu-pilot/` to retain settings.

**Uninstall:** Close Smash, delete `libssbu_cpu_pilot.nro` from the plugins folder above, then restart Smash.

### What changed

| Change | Guide |
| --- | --- |
| Let the CPU play your fighter when hosting or joining a Local Wireless match. | [Local Wireless](docs/ONLINE.md#local-wireless-on-1305) |
| Press L+R+X on Deluxe’s P1 row to step the CPU level once. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.5/README.md) |
| Other rows leave the level unchanged. Hide the window for controller stepping. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.5/README.md) |
| Enable CPU control in Quickplay waiting-room practice, introduced in 0.2.3. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.5/docs/ONLINE.md) |

### Tested on

<details>
<summary>Test results</summary>

| Feature | Hardware | Eden |
| --- | --- | --- |
| CPU plays the local fighter on either seat in Local Wireless. | Pending | Five matches |
| Press L+R+X on Deluxe’s P1 row to step the CPU level once. | no | yes |
| Other rows leave the level unchanged. Hide the window for controller stepping. | no | yes |
| Enable CPU control in Quickplay waiting-room practice, introduced in 0.2.3. | no | yes (0.2.3) |

“No” marks an unrecorded feature check.

</details>

### Known limits

- Window-aware controls require Deluxe 0.10.5 or later. Older versions keep the previous controller behavior. [Guide](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.5/docs/ONLINE.md)
- Leave the Training Modpack’s own P1-as-CPU option off while CPU Pilot drives P1.

## More

- Online play and what was checked against a vanilla console: [docs/ONLINE.md](docs/ONLINE.md)
- Rematch and replay automation: [docs/RESULTS.md](docs/RESULTS.md)
- The `ssbu-cpu-pilot-core` library, for plugins such as the Training Modpack: [docs/LIBRARY.md](docs/LIBRARY.md)
- [smash-gamepad-overlay](https://git.syntaxbyexample.com/intpa/smash-gamepad-overlay) 0.3.0 shows the CPU's inputs on P1's own layout
- Test evidence (Eden, and Switch sessions on 2026-11-02): [docs/EDEN-RESULTS.md](docs/EDEN-RESULTS.md)
- Changes by version: [CHANGELOG.md](CHANGELOG.md)

## Build

```text
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --no-default-features
pwsh -File tools/build.ps1 -Kind release   # cargo skyline build --release -> dist/release
pwsh -File tools/build.ps1 -Kind diag      # Eden build -> dist/diag
```

License: MIT, see [LICENSE](LICENSE).

> **Disclaimer:** this project was developed with the assistance of AI
> (Claude, Codex and other coding agents) under the operator's direction and
> review.

## OpenSmash / translated runtimes

For a translated profile that keeps the guest instructions intact, create an empty
`sd:/ultimate/ssbu-cpu-pilot/observe-translated` in that profile only. CPU Pilot
opens this marker read-only after native verification finds an unchanged fighter
site. The release package contains no marker. Delete it to return to the default.

Enter a local battle as the player. The install line lists the missing callbacks
while CPU Pilot observes the fighter input mapping. Both callbacks must execute
with their complete 13.0.5 instruction windows intact before the worker reports
`confirmation=observed result=installed` and the pilot can take control. A changed
window refuses confirmation. A verified native branch takes priority and reports
`confirmation=branch-verified`. Disable the pilot normally to return control.
When the log shows `confirmation=observed`, the fighter’s HUD omits the `CPU Lv<n>` tag even while the CPU is playing.
