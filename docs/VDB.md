# OpenVDB files

OpenEmber writes and reads real OpenVDB files. Two float grids are carried:
`density` and `temperature`. The CLI and the MCP server share one command,
`vdb`, for both directions; `export vdb` still simulates a scene and writes a
VDB file as well.

## CLI and MCP

```sh
# Read a VDB file and print its grids and field statistics
openember-cli vdb read examples/plume.vdb --json

# Read it and save the decoded volume as JSON for editing or another tool
openember-cli vdb read examples/plume.vdb --out plume-volume.json --json

# Write a volume JSON file to a new VDB file
openember-cli vdb write plume-volume.json --out copy.vdb --json
```

- **Arguments:** `<action>` is `read` or `write`; `<path>` is the VDB file for
  `read` or the volume JSON file for `write`.
- **Flags:** `--out <path>` is the destination volume JSON for `read`
  (optional) and the destination VDB file for `write` (required); `--json`
  prints one JSON object.
- **`read` output:** `file`, `bytes`, `grid` (`size`, `cell_size`), `grids`
  (name, class, type, active voxels, background, bounding box), `density` and
  `temperature` statistics (`min`, `max`, `nonzero`, `cells`) and
  `other_grids` (grid names in the file that were not decoded). With `--out`
  it also writes `{size, cell_size, density, temperature}`, where the arrays
  are in x-major order: `x + nx * (y + ny * z)`.
- **`write` output:** `in`, `out`, `bytes`, `grid`, `grids`, and `density`
  and `temperature` statistics.
- **Error codes:** a missing or unreadable file is `io`; a malformed or
  unsupported VDB, grid or volume JSON is `vdb`; a bad action or missing
  `--out` is `usage`.
- The MCP server exposes the same command as the `vdb` tool because its tools
  come from `openember_core::COMMANDS`.

A round trip is `vdb read in.vdb --out volume.json` followed by `vdb write
volume.json --out out.vdb`: both fields and their cells come back exactly.
The tests do this in `crates/openember-cli/tests/vdb.rs` and at the library
level in `crates/openember-io/tests/vdb_roundtrip.rs`.

## What is covered

Writing (`crates/openember-io/src/vdb.rs`):

- Two 32-bit float grids named `density` and `temperature`, both with grid
  class `fog volume` and type `Tree_float_5_4_3`.
- OpenVDB file version 224 (library tag 11.0), no compression, one 32^3 root
  node at the origin and one 16^3 node, one 8^3 leaf for each leaf block that
  has a value other than the background.
- Grids up to 128^3 cells, cubic or not. Cell size is a uniform diagonal
  affine scale; grid index (0,0,0) is the cell centre.
- A zero or chosen background value. A field that equals the background
  everywhere writes no leaves.
- Optional metadata `file_bbox_min` and `file_bbox_max`, so the reader knows
  the full grid size even when a grid is uniform.

Reading (`crates/openember-io/src/vdb_read.rs`) is built on the pure-Rust
`OpenVDB-rs` library, so real files from other tools are read as well as the
files OpenEmber writes:

- OpenVDB file versions 220 to 225, 5-4-3 trees, and the grids OpenVDB-rs
  reads: uncompressed, zip, active-mask and Blosc compressed data, plus
  16-bit packed half-float storage of float grids.
- A 32-bit float grid named `density` is required. A 32-bit float grid named
  `temperature` is decoded when present; when absent the temperature field
  is zero and the JSON shows `temperature: null`.
- Bounds come from the saved `file_bbox_min`/`file_bbox_max` metadata when it
  is present, otherwise from the active-voxel bounding box. Values are placed
  at their grid coordinates and everything else is the background value.
- The transform must be a uniform positive scale; it becomes `cell_size`.
- The dense result is limited to 256 cells along one axis and 256^3 cells in
  total. Non-finite values are refused.
- Symlinks, network paths and delayed loading are not used; the file is read
  in full.

The app's VDB Import node uses the same reader and places the density field in
the box. It still accepts the old `VDBLITE1` container for older projects.

## What is not covered

- **Writing** other grid types or classes: no vector or velocity grid, no
  level-set, no staggered MAC grid, no points, no masks. No compressed
  output. No grid larger than 128^3, and no tree with more than one 32^3
  node. Grids from Blender or Houdini are read, not rewritten to their
  preferred layout.
- **Reading** only decodes 32-bit float grids named `density` and
  `temperature`. Other names, vector velocity grids, double, integer, bool,
  mask and point grids are listed under `other_grids` and not decoded; a
  grid named `density` or `temperature` with another type is refused with a
  clear error. Only the first grid of each name is used.
- **Transforms:** uniform positive scale only. Rotated, sheared,
  non-uniform or nonlinear/frustum transforms are refused.
- **Size:** grids larger than 256 cells on an axis or 256^3 cells in total are
  refused because the reader materializes a dense array.
- **Programs:** the writer's bytes and the reader's output are checked with
  the crate's own parser, the independent `OpenVDB-rs` reader and writer, and
  the CLI round-trip tests. The file has not been opened in Blender or
  Houdini on this machine, so "opens in Blender/Houdini" is not claimed.

A sample file is in `examples/plume.vdb` with notes in `examples/README.md`.
The binary layout the writer produces is described in `docs/FORMATS.md`.
