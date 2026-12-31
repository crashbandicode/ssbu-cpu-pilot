{% raw %}
# Online input adapter — 2026-10-31

Implementation under validation. Asymmetric Eden runs `o02` and `o03` passed
the RNG-detector end check ([evidence](EDEN-RESULTS.md)); this does not prove
complete simulation noninterference.
The output is the local controller's eight-byte mapped input at `0x1751ce8`,
before normal packing/transmission. There are no fighter status, damage,
position, velocity or post-unpack input writes in the adapter.

## Strategy and observations

Strategy B follows native stage initialization. A direct think call with the
phase check removed is not justified: think reads the analysis object through
`service+0xc8` (`0x2db81c`, `0x2dc68c`, `0x2dc6d8`), whose geometry query reads
the count at `stage+0x2c` and data at `+0x38` (`0x302a10`). Manager code checks
d1/phase and supplies d0 to analysis (`0x30e694..0x30e6b4`); native completion
writes phase 2 at `0x3119cc`. A deep private-copy strategy A has not been
proved feasible or impossible.

Quickplay admission requires initialized game mode and a Quickplay battle: mode
`0x07010101` (Quickplay) or `0x07010400` (Elite Smash, which the game promotes
the Quickplay mode to), with the battle melee `0x0e` (Eden's Quickplay) or
`0x10` (Elite on a Switch, 2026-11-02); the mode's top bit is ignored. Then
the pilot requires one to four entries on distinct slots, exactly one observed
final input mapping (FIM) slot, and no native AI on any entry
(`online::online_bind`, since 0.2.10). Only the local entry must be a loaded
human controller with a single AI. A departed or eliminated peer does not
end the binding. If a controller is gone but its entry remains, both hooks
check the remaining fighter information and all eight service CPU flags
before skipping the entry. An invalid controller or a controller missing
its fighter information stops driving and manager isolation. Before 0.2.10 every
entry had to pass the local checks, so any change to a peer stopped the pilot
for the rest of the match. In R537 (2026-12-21, seat2 Bridge stream frames
162436–162566) a peer the game handed to a CPU stopped it about nine seconds
after GO. Before 0.2.9 the limit was two entries.

A CPU on any entry (an operation CPU flag in the controller, the fighter
information or the service's slot byte) reports `native_cpu` (13). The game
also hands our own fighter to a CPU after 30 seconds without input. The human selector at `0x6b7b9c` still takes the human
branch for the local slot while its own slot byte is clear. However, the Ready
lease's isolated manager call would hide or change the native AI's draws on
this console only, and think warms analysis that the native AI reads. The
manager hook therefore drops the lease when it sees a native AI. The pilot
retakes the lease after READY-GO at most `LEASE_RETAKES` (4) times per scene,
and only when no native AI remains and d0 is clear: phase 1 starts a bounded
attempt, phase 2 resumes Ready.

The game keeps one fighter manager for the whole process, and an online battle
leaves its mode in place until the next scene. Up to 0.2.12 the pilot counted
the mapped slots until the mode or the manager changed, or a results screen was
seen. A battle that the connection ended has no results screen. After such a
Quickplay match on slot 0 and an arena on slot 1, both slots were still
counted, which reads `local_pads` for the whole second fight. This is the likely
cause of the OpenSmash arena of 2026-12-30, whose log names no slots. After a
normal results screen 0.2.12 did start afresh. The lease retakes had the same
lifetime. Since 0.2.13 the slots are counted afresh once no mapping came for a
second. The lease and its retakes start afresh when the battle after such
a pause is before GO or at phase 1 (`online::new_battle`), so a network stall
inside a fight keeps them.
[Eden results](EDEN-RESULTS.md#player-number-changes-and-ice-climbers-2026-12-30-code-75d00be2)

The mapper has two callers. The bulk caller maps every assigned pad of the
console. The network producer maps only the slots the session gave this console
(`0x16d7730` compares each slot's station with its own). Since 0.2.13 the
network's slot decides as soon as the network asked once (`online::Pads`), and
the bulk mapping is left alone from then on, so several assigned pads and one
player are driven. In Eden both callers mapped the same slot; several assigned
pads were only tested on the host. The call that first shows a slot, at GO and
after such a pause, is never driven (`online::may_drive`): the network asks for
a second local player's slot later in the same frame.

In Quickplay, Elite Smash and Battle Arenas, the pilot reports `local_pads`
(12) when CPU control is requested and the network asked for more than one
slot (two players on one console), or for none while several pads are mapped.
It cannot identify a unique local player.
This may happen with rollback on Windows. The mask alone does not establish
whether rollback is active. The pilot writes after that client's pad exchange,
so driving rollback matches is unsupported.
0.2.1 admitted only `0x0e`/`0x07010101`, so in Elite on a Switch it never
armed. Since 0.2.2 the waiting practice (melee `0x0d`, any mode) and a
local-wireless battle (melee `0x01`, mode `0x02010000`; local Smash on one
console is melee `0x00`) were excluded from the offline path in that release. Only
`0x0e`/`0x07010101` has run in Eden. On the Switch the operator reported 0.2.2
working in an Elite Smash match (2026-11-02, log not read back); a regular
Quickplay battle has not run on a Switch.

Since 0.2.3 the waiting practice of Quickplay and Elite Smash (melee `0x0d` in
`0x07010101` or `0x07010400`) is its own scope, `WaitingPractice`. It is a
local practice while matchmaking runs, and the pilot drives P1 there exactly
as in Training (`online::route`: FighterEntry 0 on slot 0, no lease). The
local-wireless waiting practice stays off. An armed pilot keeps its objects
only in the scope it armed in (`online::same_scene`): when a match is found,
the first battle frame releases the practice's session without touching its
objects, and the battle admits and arms as above.
Since 0.2.7 a Battle Arena battle is admitted as well: melee `0x14` in mode
`0x07010200`, read from the Bridge's scene lines in Eden run
`ssc-r166-arena-toggle-yg-01` (2026-12-18; battle frames 86339 to 95958). The
arena room reads melee `0x00` in the same mode and stays off. In that run 0.2.5
and a 0.2.6 candidate both stayed unarmed for the whole match, because no rule
named this pair and every other `0x07xxxxxx` mode is refused. Since 0.2.9
an arena battle uses the same entry checks as Quickplay.
On 2026-12-19 build `e6d0b36` (0.2.8 code) drove the PC seat's
Mario in a two-player mock OpenSmash arena battle against an Eden seat
(`armed_level=3 reason=driving`, no `pilot cpu` re-issued in battle). What a
spectating console reads is not measured.

The state export's `reason` byte (0.2.7) says why the CPU is not driving:
the setting, no battle frames, an unsupported scope, no battle, the binding,
before GO, the analysis lease, the AI not ready, unconfirmed translated hooks,
native AI, multiple mapped slots or an unverified Local Wireless producer (`core/src/reason.rs`). The mapping
hook stores it with relaxed atomic stores; nothing waits on it.

Controller slots are resolved to entries, never assumed to equal entry IDs.
Native controller back-links, scripts, operation flags and slot mirrors are
validated. A controller that follows a leader (`ctrl+0x60`) is refused.

### Ice Climbers (since 0.2.13)

Nana has her own controller and AI object on service slot 8 + n. The
constructor `0x6b6f10` stores her leader's controller at `ctrl+0x60`, links her
AI at the leader's `ai+0x980` (`0x6b7870`) and sets the service's d0
(`0x6b78f8`), on every console. The game then runs the stage analysis and
Nana's AI itself. Up to 0.2.12 the pilot read the link as a CPU and reported
`native_cpu` for the whole match.

With d0 set the pilot takes no lease (`online::analysis`), so the manager's
draws stay the game's. Nana repeats the positions and buttons her leader's AI
object recorded (`0x2f7c80`), and thinking records there too (`0x2dbbf0`). So
the pilot thinks from a decision image of its own and puts back the whole AI
object and the service's scalars (`+0xd0..+0x204`) after each call
(`native::think_isolated`). It arms with Nana unlinked, because `0x6b8400`
gives her the rank as well. A partner without d0 is not driven beside
(`analysis`, 8). Other state that thinking reaches through the service's tables
is not isolated; the test for it is equal fighters on both consoles.

## Local Wireless on 13.0.5

The Pilot recognizes melee `0x01` and mode `0x02010000` as a Local Wireless battle.
Since 0.2.12 it accepts two to eight loaded human fighters on distinct slots (tested
with three and four, on a Switch and in Eden; five to eight not tested). Each
console needs exactly one mapped local slot and drives only the entry on that slot.
It shares Quickplay's native AI analysis and state restoration.
The pilot accepts a mapping call only from the network producer, identified by
the main-relative return address `0x1755254` on the verified game version.
The bulk caller returns to `0x17546f8` and passes through. The waiting room
continues to use the player's controls.

In three stock Eden room matches on December 13, 2026, the host and guest agreed on
placements, damage, KOs and detector end frames. With the guest pilot alone,
Isabelle recorded one KO and 71% damage against Simon (peer end frame 3086).
With the host pilot alone, Simon beat Shulk (1011). With both pilots enabled,
Shulk beat Simon (3482). The guest left the native room after each match.

*December 13, 2026 · Eden · release 04bfe74. Guest Isabelle closes in and
attacks Simon without controller input.*

<video src="media/local-wireless.mp4" autoplay muted loop playsinline controls></video>

[Open the clip](media/local-wireless.mp4)

## State accounting

| State | Lifetime / restoration | Evidence and limits |
| --- | --- | --- |
| Mapped input | Normal pack/send path | Asymmetric runs reached normal matching-frame detector ends; complete simulation state is not checked by that detector. |
| AI RNG stream 4, all 20 bytes | Private across decisions and manager calls; shared bytes restored at each return | Includes draw counter. Other eight shared streams are not rewritten. Complete indirect-call draw coverage remains unverified. |
| Controller input scratch `+0xc..+0x58` | Restored after think | Output is copied into mapped input, not left in the simulation controller. |
| Service d0 and slot-kind byte | d0 restored at manager epilogue; slot-kind restored after reset | Native human selector `0x6b7b9c..0x6b7bb0` takes the human branch while d0/slot-kind are clear, bypassing native think `0x6b8014`. |
| AI rank, derived rank values, scripts/decision state | Local AI state persists; saved rank restored when the same identity is released | `0x6b845c/60` write AI+c0c/c20; reset/think update its analysis. No proof yet of every consumer/indirect-call side effect. |
| Service phase, stage geometry, observation caches | Native phase 1→2 and warmed analysis persist to scene end | Intended as human-unused analysis. Full simulation noninterference is not established by the scoped disassembly or an RNG-only detector. |

After Ready the manager RNG lease survives pilot-off and stock transitions:
phase 2 cannot be undone by disabling input emission. A pending attempt stops
after 120 manager calls or lost intent/ownership. Online emission requires an
owned Ready lease. Results, changed singleton/manager/stage, or native CPU
presence invalidate admission. No copied AI/service is allocated.

## Sites and compatibility

The existing five Sites retain their order. Appended 64-byte guards:

- `0x30c770`: manager begin, +0x60; x19 is owner, x29 identifies the frame.
- `0x3119d0`: common manager epilogue, restoration before return.
- `0x1671650`: relied-on mode predicate validating initialized/melee globals.

The dated `card-20261031` scan finds Training Modpack's reference to
`0x30c740`. Source identifies it as a 16-byte body check, plus a replace hook
at `0x30c710`; both precede the chosen begin site. No exact new-hook reference
was reported. This bounded constant scan does not replace live guards.

Both manager sites export sharing-v1 providers, elect before guarding, cache
installed/refused state for later guests, and use independent far-chain stubs.
Their hooks remain available to registered guests when this pilot cannot run.
Both load orders and inline/far stand-ins remain runtime validation work.

## Evidence location

Operator-local disassembly, scan and gate receipts are in
`/home/intpa/ssbu-cpu-pilot-work/research/online-*` on the Yoga. Host tests exercise scope,
all slot masks, entry/slot distinctions, bounded attempts and isolation after
pilot-off. They do not establish Switch memory layouts or online safety.

{% endraw %}
