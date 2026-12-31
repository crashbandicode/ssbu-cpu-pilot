{% raw %}
# Using ssbu-cpu-pilot-core from another plugin

2026-10-31. For a plugin that wants P1-as-CPU with its own hooks and menu,
such as the Training Modpack.

## Dependency

```toml
[dependencies]
ssbu-cpu-pilot-core = { git = "https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot", rev = "<commit>" }

[target.'cfg(target_os = "switch")'.dependencies]
ssbu-cpu-pilot-core = { git = "https://git.syntaxbyexample.com/intpa/ssbu-cpu-pilot", rev = "<commit>", features = ["native"] }
```

Or a `path` to a local checkout. The crate has no dependencies and no
Skyline dependency, so it links into a plugin built with any Skyline
version. Pin a `rev` or a tag: `v0.2.1` carries core 0.1.1 and `v0.2.2` core
0.1.2; core 0.1.3 (0.2.3) and 0.1.4 (0.2.4) have no tag yet (2026-11-13);
core 0.1.5 comes with 0.2.7 (2026-12-18), core 0.1.6 with 0.2.13. The
Forgejo repository is private, so cargo needs credentials for the `git` form.

## Modules

| Module | Host-tested | What it gives |
| --- | --- | --- |
| `settings` | yes | `Settings` (P1 CPU, level 1–9, auto rematch, auto save replay), `SharedSettings` (lock-free), `parse_ini` / `write_ini` (no heap); the P1 row (0.1.1): `P1_CHOICES` (`Player`, `CPU (L1)` … `CPU (L9)`), `p1_choice`, `p1_request` (a neighbouring choice toggles Player/CPU keeping the level, the current one steps the level) |
| `combo` | yes | `Combo::step(held, enabled)` (one level step per L+R+X press), `next_level` |
| `deluxe` | yes | since 0.1.4: Online Deluxe's window state, `ssbu_online_deluxe_overlay_state_v1` (Deluxe 0.10.5+): `DeluxeOverlayStateV1`, `SYMBOL`, the flags, `rows_page` (`DELUXE_ROWS_PAGE`; no export means no rows page), `pad_steps` (the pad's L+R+X stands down while the window shows a page with rows), `request_steps` (Deluxe's L+R+X on the P1 row is the press's one step), `Retry` (look the symbol up again after a miss at most once a second) |
| `level` | yes | the 13.0.5 rank ladder (`ranks`, `rank_for`); refuses a table that differs |
| `pad` | yes | `MappedInputs` (8 bytes, the final-input-mapping output), `from_ai`, `pack` / `unpack` |
| `session` | yes | `Session::step(Frame) -> Action` (`Arm`, `Rearm`, `Think`, `Release`, `None`) |
| `hud` | yes | the "CPU Lv<n>" label in UTF-16 and ASCII |
| `results` | yes | the per-results-screen policy for auto save replay and auto rematch: steps, frame deadlines, one-port press sequences, no retry after a late signal |
| `reason` | yes | since 0.1.5: `Reason`, the byte `ssbu_cpu_pilot_state_v1` reports while the CPU is not driving (`name`, `from_u8`; values are appended, never renumbered), `frame` and `reported` |
| `online` | yes | exact online scope (a Quickplay or Elite battle: `QUICKPLAY_MODE` / `ELITE_MODE` with an `ONLINE_BATTLE_MELEE`, since 0.1.2; a Battle Arena battle, `ARENA_BATTLE`, since 0.1.5; their waiting practice is `Scope::WaitingPractice` since 0.1.3; the local-wireless waiting practice stays disabled and a `LocalWireless` battle uses the online route after verifying the network producer with `caller_allowed`), `route` (since 0.1.3: what a slot's final input mapping does per scope; the waiting practice routes like Training), `same_scene` (since 0.1.3: an armed pilot keeps its objects only in the scope it armed in), single local controller-slot election, two-entry binding and bounded stage-initialization lease |
| `native` | Switch only | `controller`, `resolve`, `ready`, `arm`, `think`, `release`, `rank_table`, `scope`, `single_human`, `stage_state`, `stage_begin` / `stage_end`, `stream_copy` (13.0.5 offsets) |

## The host's part

Per battle frame, for P1's controller (as `src/runtime.rs` does):

1. Find P1's `FighterEntry`, then `native::controller` and `native::resolve`
   (it refuses a real CPU and anything not fully loaded).
2. Build a `session::Frame` from the setting, the battle state,
   `native::ready` and ready-go, and call `Session::step`.
3. `Arm(l)`: `native::arm(base, n, rank_for(l))`, keep the old rank and the
   private stream. `Rearm(l)`: `native::release` with the kept rank, then arm.
   `Release`: `native::release` only if the objects are still the armed ones.
4. On `Arm`, `Rearm` and `Think`, write `native::think(...)` over P1's
   `MappedInputs` after the game's final input mapping (`0x1750dd0`) ran.

Every `native` call is meant for the game thread during a battle, after the
host checked the 13.0.5 version and the 64-byte guards of `0x2da180`,
`0x6b8400` and `0x2d8d40` (`src/model.rs`). The AI draws only on a private
copy of the AI random stream; the shared stream is restored before each
call returns.

Online human-only battles additionally need stage analysis before `ready`
succeeds. `src/online_runtime.rs` shows the experimental standalone adapter:
exact mode admission, controller-slot binding independent of FighterEntry
index, then a manager-wide lease. `stage_begin` must have a matching
`stage_end` at the same native call's exit. They restore the shared RNG and
d0, but not the native phase transition or stage caches. After Ready, keep
isolating manager calls even with the pilot off; stop at the owning scene's
end, not a stock transition. This requires its own guards and runtime proof;
see [ONLINE.md](ONLINE.md). Do not use the raw helpers as a readiness bypass.

## With the standalone plugin installed

`libssbu_cpu_pilot.nro` exports `ssbu_cpu_pilot_state_v1` (settings, the
armed level, since 0.2.7 the `reason` byte right after it, the last CPU
input) and `ssbu_cpu_pilot_set_v1` (replace the
settings). A host that finds them with `nn::ro::LookupSymbol` should use them
instead of driving P1 itself, so P1 is never driven twice.

{% endraw %}
