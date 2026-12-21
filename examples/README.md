# Example volume

`plume.vdb` is a small real OpenVDB file with two 32-bit float grids,
`density` and `temperature`, on a 32 x 32 x 32 grid with a cell size of
0.0675 m (a 2.16 m box). The fields are an analytic plume: density rises from
the base, temperature is hot inside the core, and both fade with height.

Read it with the CLI:

```sh
openember-cli vdb read examples/plume.vdb --json
openember-cli vdb read examples/plume.vdb --out plume-volume.json --json
```

The file is 593,167 bytes, written by `openember-cli vdb write` with the
uncompressed float 5-4-3 writer in `crates/openember-io/src/vdb.rs`. It uses
one 32^3 node and one 16^3 node, so it opens in OpenVDB-based tools that read
version 224 files. The file has not been opened in Blender or Houdini on this
machine.
