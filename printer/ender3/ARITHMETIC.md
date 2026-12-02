# Config arithmetic (provisional, 2026-11-20)

Inputs, from [MEASURED.md](MEASURED.md): probe 47.5 mm left of the nozzle (remeasured 2026-12-01, was 44.3), so `x_offset = -47.5`. Y is unmeasured, so `y_offset = 0` is a placeholder (assumed error up to 8 mm). Stock limits: X 0–235, Y 0–235, Z −5–250. The bed is assumed to span nozzle coordinates 0–235 on both axes, which is itself uncertain by a few mm.

Klipper rules, checked in the source at `KLIPPER_COMMIT`:
- `safe_z_home.home_xy_position` is a **nozzle** position (`safe_z_home.py` moves the toolhead there with no offset).
- `bed_mesh` `mesh_min`/`mesh_max` are **probe** positions. The nozzle goes to probe − offset.
- `screws_tilt_adjust` screw positions are the **nozzle** position that puts the probe over the screw.

Probe position = nozzle position + offset. So probe X can only reach −47.5 … 187.5, and the right-hand 47.5 mm of the bed is never probed.

| Item | Sum | Value |
| --- | --- | --- |
| Home position, nozzle | x = 117.5 + 47.5 = 165.0. y = 117.5 − 0 | `165.0, 117.5` |
| Mesh min, probe | x = 10 + 2 (offset error) + 10 (edge uncertainty) = 22. y = 10 + 8 + 10 = 28, rounded down to 22 so the front stays probed | `22, 22` (nozzle 69.5, 22) |
| Mesh max X, probe | reach limit 187.5; mesh stays at 180 (margin 7.5; nozzle 227.5 ≤ 235) | `180` |
| Mesh max Y, probe | 235 − 22 = 213 (nozzle 213) | `213` |
| Screw 1, front left | knob about 31.5 from each edge. nozzle x = 31.5 + 47.5 = 79.0 | `79.0, 31.5` |
| Screw 4, rear left | y = 235 − 31.5 = 203.5, rounded to 204 | `79.0, 204` |
| Screws 2 and 3, right | knob x = 203.5, nozzle would be 251.0 > 235. Clamp nozzle to 230 → probe at 182.5, 21.0 mm short of the knob | `230, 31.5` / `230, 204` |
| Purge line, nozzle | 20,20 to 120,20, 100 mm long, 8 mm of filament | in `macros.cfg` |
| Park | X 0, Y = `axis_maximum.y` (235). Z lift = min(10, max_z − z) | in `macros.cfg` |

Flagged `approximate`: the knob positions (stock guess), the right screws (clamped), the bed-to-nozzle origin, and every Y value. Screws tilt readings for the clamped right screws are extrapolations: trust the mesh, not `SCREWS_TILT_CALCULATE`, for the right side.

## Measuring y_offset with the printer (E1)

1. Home X and Y. Stick a strip of tape on the bed near the centre.
2. Jog the nozzle onto the tape and make a small mark under it. Note Mainsail's X and Y.
3. Jog Y until the CR Touch **pin** (deployed, `BLTOUCH_DEBUG COMMAND=pin_down`) is over the mark. Note X and Y.
4. `y_offset` = (nozzle Y − probe-over-mark Y), with the sign Klipper expects: probe in front of the nozzle is negative. Do the same for X to check 47.5.
5. Change `y_offset`, then recompute `home_xy_position` y = 117.5 − y_offset, the mesh Y bounds, and the screw Y values. Tighten the margins once the number is real.
