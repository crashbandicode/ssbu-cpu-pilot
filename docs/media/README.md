# README media — 2026-11-01

All three come from Eden run `m05` on the Ally (Training, Sephiroth vs a CPU
Steve, the operator's 16-plugin card set): Online Deluxe 0.10.1 `a8dcda24…`
and the ssbu-cpu-pilot 0.2.1 release build `e3033426…`. Run evidence:
`/home/intpa/ssbu-cpu-pilot/eden/runs/m05/` on the Yoga (the GIF is
`ally/gifs/cpu-pilot-page.gif` there) and [EDEN-RESULTS.md](../EDEN-RESULTS.md).

| File | SHA-256 | Source |
| --- | --- | --- |
| `cpu-pilot-page.mp4` | `41374ee3d7d6efb1c3478aee82a50b0cef5b6b862ece19d4f47fd948f1e514dd` | H.264 conversion of Eden's recording: 1280×720, 69 frames, 9.5 s, 10 fps, Eden's frame times. |
| `cpu-pilot-page-crop.png` | `2f7a4dbbc91e337cbfbcc5b9653081fb96282bff4bf727d1e0ccf542ead2e76e` | The GIF at 3.6 s (frame 24, `CPU (L6)`), box `1014,0,1272,64`, enlarged 3× (Lanczos). |
| `window-options-crop.png` | `0a0ca2648b85bcceac4ec1778c3b6e0ebf963d777cc078f6912264c6965b9165` | The GIF at 5.9 s (frame 40), box `1014,0,1272,104`, enlarged 3×. |

Crops: `/home/intpa/ssbu-cpu-pilot-work/eden/m05/crops.py <gif> <out_dir>` on the Yoga (Pillow).
