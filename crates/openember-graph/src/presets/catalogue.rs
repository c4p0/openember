//! The library catalogue: one entry per shipped preset, with the words the
//! library shows and searches.

/// One shipped preset as the library lists it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresetMeta {
    /// Name of the graph preset, also the id in the library.
    pub name: &'static str,
    /// Title shown on the card.
    pub title: &'static str,
    /// One line about the effect.
    pub description: &'static str,
    /// Words the search matches. One of `fire`, `smoke`, `explosion` or
    /// `particles` is always present.
    pub tags: &'static [&'static str],
    /// Solver resolution the preset compiles to.
    pub resolution: u32,
    /// Frames in the preset's timeline range.
    pub frames: u32,
}

/// Every preset in the library, sorted by title.
pub const CATALOGUE: [PresetMeta; 35] = [
    PresetMeta {
        name: "box_jet",
        title: "Box Jet",
        description: "A wide slot that fires a flat sheet of flame.",
        tags: &["fire", "hot", "sheet"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "candle",
        title: "Candle",
        description: "A small steady flame on a wick.",
        tags: &["fire", "slow", "small"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "chalice_smoke",
        title: "Chalice Smoke",
        description: "Smoke pouring over the rim of a chalice mesh.",
        tags: &["smoke", "mesh", "slow"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "campfire_ring",
        title: "Campfire Ring",
        description: "A ring of flame with a cool middle.",
        tags: &["fire", "ring", "warm"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "chimney_smoke",
        title: "Chimney Smoke",
        description: "A thin column of smoke that the wind bends.",
        tags: &["smoke", "slow", "wind"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "dry_ice",
        title: "Dry Ice",
        description: "Cold fog that pours over the floor and sinks.",
        tags: &["smoke", "cold", "slow"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "dust_devil",
        title: "Dust Devil",
        description: "A spinning column of dust that never burns.",
        tags: &["smoke", "dust", "spin"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "dust_jet",
        title: "Dust Jet",
        description: "A cool, fast jet that shoots sideways.",
        tags: &["smoke", "dust", "fast"],
        resolution: 128,
        frames: 120,
    },
    PresetMeta {
        name: "explosion_box",
        title: "Explosion in a Box",
        description: "A short blast that fills the box.",
        tags: &["explosion", "fire", "fast"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "fire_tornado",
        title: "Fire Tornado",
        description: "A spinning column of fire.",
        tags: &["fire", "spin", "hot"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "funnel_flame",
        title: "Funnel Flame",
        description: "A flame rising out of a funnel mesh.",
        tags: &["fire", "mesh", "hot"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "floor_mask",
        title: "Floor Mask",
        description: "A thin sheet of smoke held to the floor.",
        tags: &["smoke", "mask", "flat"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "ghost_wisp",
        title: "Ghost Wisp",
        description: "A pale wisp that drifts and curls.",
        tags: &["smoke", "slow", "thin"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "hollow_torus",
        title: "Hollow Torus",
        description: "A ring of smoke with nothing in its middle.",
        tags: &["smoke", "ring", "still"],
        resolution: 128,
        frames: 120,
    },
    PresetMeta {
        name: "hot_lowjet",
        title: "Hot Low Jet",
        description: "A slow, hot jet that curls up by its own lift.",
        tags: &["fire", "slow", "warm"],
        resolution: 128,
        frames: 120,
    },
    PresetMeta {
        name: "jet_engine",
        title: "Jet Engine",
        description: "A hot exhaust that shoots sideways and down.",
        tags: &["fire", "fast", "hot"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "look_fire",
        title: "Fire Look",
        description: "The box jet with a warm light and the fire look.",
        tags: &["fire", "light", "look"],
        resolution: 128,
        frames: 120,
    },
    PresetMeta {
        name: "muzzle_flash",
        title: "Muzzle Flash",
        description: "A fast, flat flash with a thin trail.",
        tags: &["explosion", "fire", "fast"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "noise_burst",
        title: "Noise Burst",
        description: "A jet torn apart by noise.",
        tags: &["smoke", "noise", "fast"],
        resolution: 128,
        frames: 120,
    },
    PresetMeta {
        name: "plume_around_box",
        title: "Plume Around a Box",
        description: "A hot plume splits around a box and closes above it.",
        tags: &["fire", "smoke", "collider", "box"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "smoke_ball_hard",
        title: "Smoke Ball",
        description: "A dense ball of smoke that keeps a hard edge.",
        tags: &["smoke", "iso", "dense"],
        resolution: 128,
        frames: 81,
    },
    PresetMeta {
        name: "smoke_block",
        title: "Smoke Block",
        description: "A cuboid slab of grey smoke that holds shape.",
        tags: &["smoke", "block", "still"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "smoke_floor_plane",
        title: "Smoke over a Floor Plane",
        description: "Grey smoke spreads along a solid floor plane.",
        tags: &["smoke", "collider", "plane", "slow"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "smoke_wall",
        title: "Smoke Wall",
        description: "A wall that holds the smoke on one side.",
        tags: &["smoke", "mask", "test"],
        resolution: 128,
        frames: 120,
    },
    PresetMeta {
        name: "steam_vent",
        title: "Steam Vent",
        description: "A thin column of steam from a small vent.",
        tags: &["smoke", "steam", "slow"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "thick_flame_floor",
        title: "Thick Flame",
        description: "A broad, dense flame sitting on the floor.",
        tags: &["fire", "iso", "hot", "wide"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "hot_flame_iso",
        title: "Hot Flame",
        description: "A tall flame with an orange core for the isosurface pass.",
        tags: &["fire", "iso", "hot"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "thick_smoke_iso",
        title: "Thick Smoke",
        description: "A thick smoke column with folds you can see.",
        tags: &["smoke", "iso", "dense"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "two_emitters",
        title: "Two Emitters",
        description: "A hot core inside a cool box of smoke.",
        tags: &["fire", "smoke", "mix"],
        resolution: 128,
        frames: 120,
    },
    PresetMeta {
        name: "vortex_plume",
        title: "Vortex Plume",
        description: "A plume twisted by a vortex force.",
        tags: &["smoke", "spin", "force"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "waterfall_mist",
        title: "Waterfall Mist",
        description: "Mist that falls from a wide lip and spreads.",
        tags: &["smoke", "mist", "fall"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "wind_past_sphere",
        title: "Wind Past a Sphere",
        description: "A wind stream curls into a wake behind a sphere.",
        tags: &["smoke", "collider", "sphere", "fast"],
        resolution: 128,
        frames: 91,
    },
    PresetMeta {
        name: "wind_bent_flame",
        title: "Wind-Bent Flame",
        description: "A flame on the floor bent by wind.",
        tags: &["fire", "wind", "force"],
        resolution: 128,
        frames: 120,
    },
    PresetMeta {
        name: "wind_gust",
        title: "Wind Gust",
        description: "A plume pushed over by a gust.",
        tags: &["smoke", "wind", "force"],
        resolution: 128,
        frames: 120,
    },
    PresetMeta {
        name: "vortex_spin",
        title: "Vortex Spin",
        description: "A smoke plume spun by a vortex.",
        tags: &["smoke", "vortex", "force"],
        resolution: 128,
        frames: 120,
    },
];

/// The catalogue entry for a preset name.
pub fn find_meta(name: &str) -> Option<&'static PresetMeta> {
    CATALOGUE.iter().find(|meta| meta.name == name)
}

/// Every catalogue entry, in title order.
pub fn catalogue() -> &'static [PresetMeta] {
    &CATALOGUE
}
