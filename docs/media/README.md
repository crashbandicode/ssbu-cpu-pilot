{% raw %}
# README media

The clip comes from Eden run `filmx1-b2-yoga-2` on the Yoga (2026-11-28,
Training, Mario vs a CPU Link, the test card's plugins with TrainingRooms
rc.16 and gamepad overlay v0.5.0): Online Deluxe `39dc8b8c…` (0.10.9, not
released) and the ssbu-cpu-pilot 0.2.4 release build `abd305e6…`. Run
evidence:
`/home/intpa/smash-training-lobby/artifacts/phase23/refilm/other/film-x1/takes/filmx1-b2-yoga-2/`.

The two stills come from Eden run `m05` on the Ally (2026-11-01, Training,
Sephiroth vs a CPU Steve, the operator's 16-plugin card set): Online Deluxe
0.10.1 `a8dcda24…` and the ssbu-cpu-pilot 0.2.1 release build `e3033426…`.
Run evidence: `/home/intpa/ssbu-cpu-pilot/eden/runs/m05/` on the Yoga (the GIF
is `ally/gifs/cpu-pilot-page.gif` there) and [EDEN-RESULTS.md](../EDEN-RESULTS.md).

| File | SHA-256 | Source |
| --- | --- | --- |
| `cpu-pilot-page.mp4` | `10df0e062465cd70f44d907a1bbec28c08b07f499a0fae069f1c5cb25d450af8` | H.264 encode of a 60 fps capture of Eden's window in run `filmx1-b2-yoga-2`: seconds 1 to 14 of the take, 1280×720 (scaled from 1920×1080), 779 frames, 13.0 s. |
| `cpu-pilot-page-crop.png` | `2f7a4dbbc91e337cbfbcc5b9653081fb96282bff4bf727d1e0ccf542ead2e76e` | Run `m05`: the GIF at 3.6 s (frame 24, `CPU (L6)`), box `1014,0,1272,64`, enlarged 3× (Lanczos). |
| `window-options-crop.png` | `0a0ca2648b85bcceac4ec1778c3b6e0ebf963d777cc078f6912264c6965b9165` | Run `m05`: the GIF at 5.9 s (frame 40), box `1014,0,1272,104`, enlarged 3×. |

Crops: `/home/intpa/ssbu-cpu-pilot-work/eden/m05/crops.py <gif> <out_dir>` on the Yoga (Pillow).

{% endraw %}
