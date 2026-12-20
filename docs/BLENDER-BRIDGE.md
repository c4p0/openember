# Blender bridge

`openember blender` exports an `.ember` project as a ready-to-run Blender
package. One command simulates the project and writes everything Blender needs:

```
package/
  vdb/
    plume_0000.vdb
    plume_0001.vdb
    ...
  openember_to_blender.py
  blender_bridge.json
```

OpenEmber writes the VDB sequence with the same headless render path as
`openember render --format vdb`. It writes no Python of its own: the `.py` file
is text generated for Blender, and Blender runs it with `blender --python`.

## Command

```sh
openember blender <project.ember> --out <folder> [--frame START-END] [--res N] [--json]
```

| Flag | Default | Meaning |
| --- | --- | --- |
| `<project.ember>` | required | The `.ember` project file to export. |
| `--out <folder>` | `blender_bridge` | Output folder. The command creates it and `vdb/` inside it. |
| `--frame START-END` | the project export window | Inclusive frame range. `0-120` and `0..120` both work, and a comma list of ranges works as in `render`. |
| `--res N` | the Render node `render_resolution` | VDB grid size along one axis, 1 to 1024. On the CPU fallback the grid is capped at 32³, like `render`. |
| `--json` | off | Print one JSON object with the paths, frame range, frame rate, grid size, frame list and byte count. |

The VDB file names follow the project export pattern (`{name}_{frame:04}.vdb`
by default), so Blender reads the trailing frame number as the sequence index.
The frame rate written to the script is the Simulation node's `frame_rate`
(the rate the solver samples frames at), not the timeline display rate.

Errors use the same stable codes as every other command: `usage` for a bad
flag, `io` for a missing file, `project` for a project that does not parse, and
`export` when the VDB run writes no frame.

## Run it in Blender

From a terminal:

```sh
blender --python package/openember_to_blender.py
```

Or in Blender: **Scripting** workspace → **Open** → pick
`openember_to_blender.py` → **Run Script**.

The script:

1. Resets the scene to an empty metric scene, then creates an `OpenEmber`
   collection.
2. Imports every VDB frame in `package/vdb/` as one animated Volume object,
   using Blender's VDB sequence import. If the Blender build cannot import a
   sequence, it falls back to one Volume object per frame with constant
   visibility keyframes.
3. Builds an `OpenEmber Volume` material: a Principled Volume node whose
   density comes from the VDB `density` grid and whose emission colour comes
   from the `temperature` grid through a Blackbody node. The starting look
   values sit at the top of the script (`DENSITY`, `EMISSION_STRENGTH`,
   `TEMPERATURE_SCALE`, `TEMPERATURE_OFFSET`); edit them after the run.
4. Sets the scene frame range, frame rate, a 1920×1080 Cycles render, a dark
   world, AgX colour management (Filmic on older Blender) and a 40 mm camera on
   a 3/4 view aimed at the domain centre.
5. Prints `OpenEmber bridge ready: ...` with the frame count, frame rate, grid
   and volume count.

Then press Space to play, or F12 to render the current frame.

## Manifest

`blender_bridge.json` records the package:

```json
{
  "format": "openember-blender-bridge",
  "version": 1,
  "project": "scene.ember",
  "out": "package",
  "vdb_folder": "vdb",
  "script": "openember_to_blender.py",
  "frames": [0, 120],
  "frame_count": 121,
  "frame_rate": 60,
  "grid": [128, 128, 128],
  "vdb_files": [
    {"frame": 0, "file": "vdb/plume_0000.vdb", "bytes": 123456}
  ],
  "blender": {
    "run": "blender --python package/openember_to_blender.py",
    "engine": "CYCLES",
    "view_transform": "AgX",
    "material": "OpenEmber Volume"
  }
}
```

The script resolves `vdb/` relative to its own folder, so the whole package
folder can be moved or copied to another machine as one unit.

## Limits

- The VDB holds the `density` and `temperature` grids of the main grid. Extra
  simulation grids and particle sprites are not part of the bridge.
- Blender is not bundled and is not called by OpenEmber. The script text is
  compiled and checked as Python in the test suite, but OpenEmber's tests do
  not launch Blender.
- The generated material is a starting point, not a final look. Colour,
  density scale and emission are plain numbers at the top of the script.
- The camera is a fixed 3/4 view of the 2.16 m domain; replace it with your own
  shot camera in Blender.
