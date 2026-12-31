# Changelog

## v0.2.13

- The CPU now drives your fighter in online and Local Wireless matches with Ice Climbers, on either side. Before, the pilot took Nana's own computer control for a CPU player and stood still until the game ended the match for inactivity.
- While Nana's AI runs, the pilot keeps its own decisions out of the game's AI data, so that Nana acts the same on every console.
- The CPU now drives you in every online battle, also when your player number changes from one battle to the next. Before, it could stand still with the reason `local_pads`, for example as P2 in an arena after a Quickplay match as P1, because it still counted the slot of the last battle.
- The sixth online battle in a row without a break in the waiting practice, as in an arena, can no longer use up the pilot's stage analysis.
- With several paired controllers, the slot the network gives you decides. Two players on one console are still not driven online.
- Tested in the Eden emulator, not on a Switch.

## v0.2.12

- The pilot now plays in Local Wireless rooms of up to eight fighters. Before, it only played Local Wireless matches of two. Each console drives only its own fighter.
- Tested on a Nintendo Switch in Local Wireless matches of three and four, and in the Eden emulator in matches of four. Matches of five to eight fighters are not tested yet.
- Quickplay, Elite Smash and Battle Arena still allow two to four fighters. Two-player matches, offline modes and Nintendo online work as in v0.2.11.
- With the pilot on slots 5 to 8, the fighter's name tag does not show `CPU Lv<n>`. The pilot still drives it.

## v0.2.11

- Fixes a memory error. Each time the plugin created a thread or a condition variable (which threads use to wait for each other), it wrote past the end of the memory it had reserved. This could cause rare random crashes. The plugin is now built with a corrected standard library.
- No feature or behaviour changes.

## v0.2.10

- In a three- or four-player online match, the CPU keeps driving when another player leaves or is eliminated. Only your own fighter must remain a live human fighter. Before, any change to another player's fighter stopped the pilot for the rest of the match.
- The pilot now stands down when the game hands a departed player's fighter to a computer player, or when another fighter has a second native AI. The new state reason `native_cpu` (13) reports this. The game may then run its own AI analysis, and driving beside it has not been shown to leave the match unchanged. The analysis lease is also dropped then. The pilot retakes it, at most four times in a match, once no native AI remains.
- Local Wireless and offline play are unchanged.

## v0.2.9 (not published on its own; released in v0.2.10)

- Quickplay, Elite Smash and Battle Arena matches on the game's own netcode now allow two to four human fighters on distinct slots. The pilot still requires one local mapping. Local Wireless was limited to two players in that release.
- The new state reason `local_pads` (12) explains why the pilot stands down after observing multiple mapped slots in an online battle. This can occur with Windows rollback. The pilot cannot drive the controller input exchanged by rollback.

## v0.2.8

- On a translated PC runtime, P1 can now be set to CPU before the first battle of a session, from automation (`ssbu_cpu_pilot_set_v1`) or the Online Deluxe row. Before, the setting was refused until a battle had confirmed the pilot's hooks. A player who went straight online therefore played the first online battle with P1 still the player. The CPU still drives only after the hooks are confirmed in battle.

## v0.2.7 (not published separately; included in v0.2.8)

- The CPU can now drive your fighter in a two-player Battle Arena match. Earlier versions recognised only Quickplay and Elite Smash battles online, so the pilot stayed off in an arena.
- `ssbu_cpu_pilot_state_v1` reports why the CPU is not driving in a `reason` byte (`ssbu-cpu-pilot-core` `reason::Reason`). The structure's size and other fields are unchanged; older pilots leave the byte 0.

## v0.2.6

- CPU Pilot can confirm its two fighter hooks by observing them execute on translated runtimes that keep the original game instructions.

## v0.2.5

- Fixed Local Wireless control when TrainingRooms loads first. Either load order works. The pilot logs `local_wireless=driven` once per match after its first mapped input write.

- The CPU can now drive your own fighter in a two-player Local Wireless match on Smash 13.0.5, whether you host or join. Select your fighter and ready up as usual.
- If the pilot cannot verify the local network input producer, it leaves the input untouched and logs `local_wireless=mapping_skipped reason=unverified_producer` once.
- Five Eden matches covered guest-only, host-only and both-seat pilots, including Eden Connect as guest and host. Both peers agreed on results and detector end frames in all five.

## v0.2.4

Changed November 11, 2026. Published November 13, 2026.

CPU Pilot v0.2.4 (2026-11-13) is for players using CPU Pilot alongside Online Deluxe’s window.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [23.5.0](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [1.12.2](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up after failed module loads. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the logging queue during simultaneous writes. |
| Online Deluxe (for menu controls) | [0.10.5 or later](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/latest) | — | — |

### Copy to the SD card

1. Close Smash. Download [libssbu_cpu_pilot.nro](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/releases/download/v0.2.4/libssbu_cpu_pilot.nro).
2. Copy it to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libssbu_cpu_pilot.nro`. Create missing folders, then restart Smash.

Keep `SHA256SUMS.txt` and `manifest.json` on your computer for file verification.

**Update:** Replace the old NRO at that path. Keep `sd:/ultimate/ssbu-cpu-pilot/` to retain settings.

**Uninstall:** Close Smash, delete `libssbu_cpu_pilot.nro` from the plugins folder above, then restart Smash.

### What changed

| Change | Guide |
| --- | --- |
| Press L+R+X on Deluxe’s P1 row to step the CPU level once. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.4/README.md) |
| Other rows leave the level unchanged. Hide the window for controller stepping. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.4/README.md) |
| Enable CPU control in Quickplay waiting-room practice, introduced in 0.2.3. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.4/docs/ONLINE.md) |

### Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| Press L+R+X on Deluxe’s P1 row to step the CPU level once. | no | yes |
| Other rows leave the level unchanged. Hide the window for controller stepping. | no | yes |
| Enable CPU control in Quickplay waiting-room practice, introduced in 0.2.3. | no | yes (0.2.3) |

“No” means no recorded test of that feature for this release.

### Known limits

- Window-aware controls require Deluxe 0.10.5 or later. Older versions keep the previous controller behavior. [Guide](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.4/docs/ONLINE.md)
- Leave the Training Modpack’s own P1-as-CPU option off while CPU Pilot drives P1.

## v0.2.3

CPU Pilot v0.2.3 (2026-11-11) is for players who want the CPU to practice while waiting for Quickplay.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [latest](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [latest](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up after failed module loads. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the logging queue during simultaneous writes. |
| Online Deluxe (for menu controls) | [0.10.1 or later](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/latest) | — | — |

### Copy to the SD card

1. Open the [v0.2.4 release](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/releases/tag/v0.2.4), which includes this change.
2. With Smash closed, copy `libssbu_cpu_pilot.nro` to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libssbu_cpu_pilot.nro`, then restart Smash.

**Update:** Replace the old NRO at that path. Keep `sd:/ultimate/ssbu-cpu-pilot/` to retain settings.

**Uninstall:** Close Smash, delete `libssbu_cpu_pilot.nro` from the plugins folder above, then restart Smash.

### What changed

| Change | Guide |
| --- | --- |
| Set P1 to CPU in Quickplay waiting-room practice. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.3/docs/ONLINE.md) |

### Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| Set P1 to CPU in Quickplay waiting-room practice. | no | yes |

“No” means no recorded test of that feature for this release.

### Known limits

- This tag has source only. Install v0.2.4 for the published plugin containing this change. [Guide](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.3/docs/ONLINE.md)
- Leave the Training Modpack’s own P1-as-CPU option off while CPU Pilot drives P1.

## v0.2.2

CPU Pilot v0.2.2 (2026-11-02) is for players who want CPU control in Elite Smash.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [latest](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [latest](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up after failed module loads. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the logging queue during simultaneous writes. |
| Online Deluxe (for menu controls) | [0.10.1 or later](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/latest) | — | — |

### Copy to the SD card

1. Close Smash. Download [libssbu_cpu_pilot.nro](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/releases/download/v0.2.2/libssbu_cpu_pilot.nro).
2. Copy it to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libssbu_cpu_pilot.nro`. Create missing folders, then restart Smash.

Alternatively, open [ssbu-cpu-pilot-v0.2.2-sd.zip](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/releases/download/v0.2.2/ssbu-cpu-pilot-v0.2.2-sd.zip) and copy its `atmosphere/` folder to the SD root. Its `README.txt` stays on your computer.

Keep `SHA256SUMS.txt` and `manifest.json` on your computer for file verification.

**Update:** Replace the old NRO at that path. Keep `sd:/ultimate/ssbu-cpu-pilot/` to retain settings.

**Uninstall:** Close Smash, delete `libssbu_cpu_pilot.nro` from the plugins folder above, then restart Smash.

### What changed

| Change | Guide |
| --- | --- |
| Allow the CPU to control P1 in Elite Smash battles. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.2/docs/ONLINE.md) |
| Keep CPU Pilot disabled in local wireless and waiting-room practice. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.2/docs/ONLINE.md) |
| Hand P1 to the CPU and back in Training as before. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.2/README.md) |

### Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| Allow the CPU to control P1 in Elite Smash battles. | yes | no |
| Keep CPU Pilot disabled in local wireless and waiting-room practice. | no | no |
| Hand P1 to the CPU and back in Training as before. | no | yes |

“No” means no recorded test of that feature for this release.

### Known limits

- Elite Smash worked on the operator’s Switch. Regular Quickplay remained untested there. Local wireless is unsupported. [Guide](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.2/docs/ONLINE.md)
- Leave the Training Modpack’s own P1-as-CPU option off while CPU Pilot drives P1.

## v0.2.1

CPU Pilot v0.2.1 (2026-11-01) is for players who want to see and change P1’s CPU level.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [latest](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [latest](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up after failed module loads. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the logging queue during simultaneous writes. |
| Online Deluxe (for menu controls) | [0.10.1 or later](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/latest) | — | — |

### Copy to the SD card

1. Close Smash. Download [libssbu_cpu_pilot.nro](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/releases/download/v0.2.1/libssbu_cpu_pilot.nro).
2. Copy it to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libssbu_cpu_pilot.nro`. Create missing folders, then restart Smash.

Alternatively, open [ssbu-cpu-pilot-v0.2.1-sd.zip](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/releases/download/v0.2.1/ssbu-cpu-pilot-v0.2.1-sd.zip) and copy its `atmosphere/` folder to the SD root. Its `README.txt` stays on your computer.

Keep `SHA256SUMS.txt` and `manifest.json` on your computer for file verification.

**Update:** Replace the old NRO at that path. Keep `sd:/ultimate/ssbu-cpu-pilot/` to retain settings.

**Uninstall:** Close Smash, delete `libssbu_cpu_pilot.nro` from the plugins folder above, then restart Smash.

### What changed

| Change | Guide |
| --- | --- |
| Read the saved level on the P1 row. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.1/README.md) |
| Press L+R+X on the P1 row to cycle levels 1–9. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.1/README.md) |
| Press ZR+Left or Right to switch control and keep the level. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.1/README.md) |

### Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| Read the saved level on the P1 row. | no | yes |
| Press L+R+X on the P1 row to cycle levels 1–9. | no | yes |
| Press ZR+Left or Right to switch control and keep the level. | no | yes |

“No” means no recorded test of that feature for this release.

### Known limits

- The row shortcut requires Online Deluxe 0.10.1 or later. Controller stepping still works in battle. [Guide](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.1/docs/ONLINE.md)
- Leave the Training Modpack’s own P1-as-CPU option off while CPU Pilot drives P1.

## v0.2.0

CPU Pilot v0.2.0 (2026-11-01) is for players who want automatic online replays and rematches.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [latest](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [latest](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up after failed module loads. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the logging queue during simultaneous writes. |
| Online Deluxe (for menu controls) | [0.10.0 or later](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/latest) | — | — |

### Copy to the SD card

1. Close Smash. Download [libssbu_cpu_pilot.nro](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/releases/download/v0.2.0/libssbu_cpu_pilot.nro).
2. Copy it to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libssbu_cpu_pilot.nro`. Create missing folders, then restart Smash.

Alternatively, open [ssbu-cpu-pilot-v0.2.0-sd.zip](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/releases/download/v0.2.0/ssbu-cpu-pilot-v0.2.0-sd.zip) and copy its `atmosphere/` folder to the SD root. Its `README.txt` stays on your computer.

Keep `SHA256SUMS.txt` and `manifest.json` on your computer for file verification.

**Update:** Replace the old NRO at that path. Keep `sd:/ultimate/ssbu-cpu-pilot/` to retain settings.

**Uninstall:** Close Smash, delete `libssbu_cpu_pilot.nro` from the plugins folder above, then restart Smash.

### What changed

| Change | Guide |
| --- | --- |
| Open CPU Pilot’s dedicated page in Online Deluxe. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.0/README.md) |
| Save an online replay before answering the rematch prompt. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.0/docs/RESULTS.md) |
| Use both automatic actions with either player or CPU control. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.0/docs/RESULTS.md) |

### Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| Open CPU Pilot’s dedicated page in Online Deluxe. | no | yes |
| Save an online replay before answering the rematch prompt. | no | yes (diagnostic build) |
| Use both automatic actions with either player or CPU control. | no | yes (diagnostic build) |

“No” means no recorded test of that feature for this release.

### Known limits

- P1 starts under player control after every boot. Only the player controls menus. [Guide](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.2.0/docs/ONLINE.md)
- Leave the Training Modpack’s own P1-as-CPU option off while CPU Pilot drives P1.

## v0.1.0

CPU Pilot v0.1.0 (2026-10-31) is for players trying the game’s CPU in P1’s place.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [latest](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [latest](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up after failed module loads. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the logging queue during simultaneous writes. |
| Online Deluxe (for menu controls) | [0.5.3 or later](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/latest) | — | — |

### Copy to the SD card

1. Close Smash. Download [libssbu_cpu_pilot.nro](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/releases/download/v0.1.0/libssbu_cpu_pilot.nro).
2. Copy it to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libssbu_cpu_pilot.nro`. Create missing folders, then restart Smash.

Alternatively, open [ssbu-cpu-pilot-v0.1.0-sd.zip](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/releases/download/v0.1.0/ssbu-cpu-pilot-v0.1.0-sd.zip) and copy its `atmosphere/` folder to the SD root. Its `README.txt` stays on your computer.

Keep `SHA256SUMS.txt` and `manifest.json` on your computer for file verification.

**Update:** Replace the old NRO at that path. Keep `sd:/ultimate/ssbu-cpu-pilot/` to retain settings.

**Uninstall:** Close Smash, delete `libssbu_cpu_pilot.nro` from the plugins folder above, then restart Smash.

### What changed

| Change | Guide |
| --- | --- |
| Give P1 to the CPU, take control back, or cycle levels with L+R+X. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.1.0/README.md) |
| Change P1 and automatic result actions on Deluxe’s Plugins page. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.1.0/README.md) |
| Play one-on-one Quickplay with the CPU driving local inputs. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.1.0/docs/ONLINE.md) |
| Show the CPU’s inputs with Gamepad Overlay 0.2.0. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.1.0/README.md) |

### Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| Give P1 to the CPU, take control back, or cycle levels with L+R+X. | no | yes |
| Change P1 and automatic result actions on Deluxe’s Plugins page. | no | yes |
| Play one-on-one Quickplay with the CPU driving local inputs. | no | yes |
| Show the CPU’s inputs with Gamepad Overlay 0.2.0. | no | yes |

“No” means no recorded test of that feature for this release.

### Known limits

- Eden checks used diagnostic or earlier builds. Automatic replay saving in this version is offline only. [Guide](https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot/src/tag/v0.1.0/docs/ONLINE.md)
- Leave the Training Modpack’s own P1-as-CPU option off while CPU Pilot drives P1.
