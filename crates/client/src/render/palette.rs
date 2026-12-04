//! Region palettes. Every colour the floors, the objects, the minimap and
//! the characters are drawn with comes from here, so a new region only adds
//! one `Region` constant. The light and shade of a solid are not listed:
//! `solid.rs` derives its faces and outlines from one colour (`Shades`).
//!
//! The colours are the ones of the approved references:
//! `docs/superpowers/specs/assets/plaza-objects.html` (objects),
//! `map-layout.html` (floors) and the HUD sheet of M1.5 Task 3 (minimap).

use lambdaria_shared::map::ObjectKind;

use super::color::Rgba;

/// Two or three tones of one floor, picked per tile by a hash, so a large
/// field does not look like wallpaper.
pub type Tones<const N: usize> = [Rgba; N];

/// The floors of a region (spec 11): grass with tufts, cobblestones,
/// planks, sand, water with foam, field soil with furrows.
// Book ch. 5 (structs): one struct per group of colours; `Copy` because a
// palette is a few dozen bytes and is only read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FloorColors {
    pub grass: Tones<3>,
    /// The dark and the light blades of the tufts.
    pub tuft: Tones<2>,
    /// The odd flowers in the grass: stem and three petal colours.
    pub stem: Rgba,
    pub petals: Tones<3>,
    /// Packed earth paths and the specks on them (dark, light).
    pub path: Tones<2>,
    pub path_speck: Tones<2>,
    /// The mortar between cobblestones, the stones and their lit edge.
    pub mortar: Rgba,
    pub stones: Tones<3>,
    pub stone_edge: Rgba,
    pub sand: Tones<2>,
    pub sand_speck: Rgba,
    /// Shallow and deep water, the glints on it and the foam at the shore.
    pub water: Tones<2>,
    pub glint: Rgba,
    pub foam: Rgba,
    /// Outdoor planks (the pier): two tones by row, the seams, the lit edge.
    pub planks: Tones<2>,
    pub plank_seam: Rgba,
    pub plank_edge: Rgba,
    /// The planks of a room's floor, lighter than the pier.
    pub room_planks: Tones<2>,
    pub room_seam: Rgba,
    pub room_joint: Rgba,
    pub room_edge: Rgba,
    /// Field soil, its furrows and the lit ridge beside each furrow.
    pub soil: Tones<2>,
    pub furrow: Rgba,
    pub ridge: Rgba,
    /// The side of the slab the map stands on: earth, water, a room's floor.
    pub slab_earth: Rgba,
    pub slab_water: Rgba,
    pub slab_room: Rgba,
}

/// The colours every object shares, from the object sheet's palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectColors {
    pub wood: Rgba,
    pub wood_dark: Rgba,
    /// Trunks, posts and table legs.
    pub wood_deep: Rgba,
    pub bark: Rgba,
    /// Dark metal: lamp posts, bench legs, screens' frames.
    pub metal: Rgba,
    pub stone: Rgba,
    /// The porch slabs in front of a building, their seams and the door mat.
    pub porch: Rgba,
    pub porch_top: Rgba,
    pub porch_seam: Rgba,
    pub door_mat: Rgba,
    pub door_mat_top: Rgba,
    /// The foundation under the walls and the door step.
    pub plinth: Rgba,
    pub step: Rgba,
    pub step_top: Rgba,
    /// Window frames and glass, by day and lit at night.
    pub frame: Rgba,
    pub frame_side: Rgba,
    pub glass: Rgba,
    pub glass_lit: Rgba,
    /// The door's dark frame, its leaf and the brass knob.
    pub door_frame: Rgba,
    pub door: Rgba,
    pub brass: Rgba,
    /// Chimney bricks and their cap; the smoke is `LifeColors::smoke`.
    pub chimney: Rgba,
    pub chimney_cap: Rgba,
    /// Lamp glass and its lit top.
    pub lamp: Rgba,
    pub lamp_top: Rgba,
    /// Leaves, darkest first, and the dark edge of a canopy.
    pub leaves: Tones<4>,
    pub canopy_edge: Rgba,
    /// A pine's four tiers, darkest at the bottom, and their outline.
    pub pine: Tones<4>,
    pub pine_edge: Rgba,
    /// The soft shadow on the ground under a tree.
    pub ground_shadow: Rgba,
    /// Fountain water and its jets.
    pub pool: Rgba,
    pub jet: Rgba,
    pub fence: Rgba,
    pub fence_top: Rgba,
    pub fence_cap: Rgba,
    /// Flower bed soil and its rim.
    pub bed: Rgba,
    pub bed_top: Rgba,
    /// Paper, posters and book spines: bright spots on furniture.
    pub paper: Rgba,
    pub brights: Tones<4>,
    /// Upholstery: chairs, the sofa.
    pub red: Rgba,
    pub red_leg: Rgba,
    pub fabric: Rgba,
    pub fabric_dark: Rgba,
    pub cushion: Rgba,
    /// Screens: off, and the glow of a code editor or a show.
    pub screen: Rgba,
    pub screen_lit: Tones<4>,
    /// Pot clay, its rim, and the plant's leaves.
    pub clay: Rgba,
    pub clay_rim: Rgba,
    pub plant: Tones<4>,
    pub plant_edge: Rgba,
    /// The rug's border, field and centre.
    pub rug: Tones<3>,
    /// The fountain's ripples.
    pub ripple: Rgba,
    /// The lighter tier of a round canopy's rim.
    pub canopy_edge_top: Rgba,
    /// The top pane of a window by day.
    pub glass_top: Rgba,
    /// A light wood for drawer fronts and sign boards; dark legs.
    pub wood_light: Rgba,
    pub leg_dark: Rgba,
    /// The bookshelf, its top and the book spines.
    pub shelf: Rgba,
    pub shelf_top: Rgba,
    pub books: Tones<7>,
    /// The office chair's seat and back.
    pub office: Rgba,
    pub office_top: Rgba,
    /// A monitor's top, the keyboard, a line on paper, the notice board's
    /// top.
    pub monitor_top: Rgba,
    pub keys: Rgba,
    pub paper_line: Rgba,
    pub board_top: Rgba,
    /// The study room: the walls (north face, west face, panels), the
    /// skirting and the chalkboard.
    pub room_wall_north: Rgba,
    pub room_wall_west: Rgba,
    pub room_wall_top: Rgba,
    pub room_panel_north: Rgba,
    pub room_panel_west: Rgba,
    pub skirting_north: Rgba,
    pub skirting_west: Rgba,
    pub rail_north: Rgba,
    pub rail_west: Rgba,
    pub chalkboard: Rgba,
    pub chalk: Rgba,
    /// Window curtains, the night sky through a window and its stars.
    pub curtain: Rgba,
    pub sky_night: Tones<2>,
    pub star: Rgba,
    /// The poster's colours and the doorway's dark inside.
    pub poster: Tones<3>,
    pub doorway: Tones<2>,
}

/// One building look: its walls, its roof and its door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingColors {
    pub wall: Rgba,
    pub roof: Rgba,
    pub door: Rgba,
}

/// The flat colours of the minimap (HUD sheet, M1.5 Task 3, choice 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinimapColors {
    pub grass: Rgba,
    pub path: Rgba,
    pub cobble: Rgba,
    pub sand: Rgba,
    pub water: Rgba,
    pub planks: Rgba,
    pub soil: Rgba,
    /// Objects the sheet gives no colour.
    pub other: Rgba,
    /// You: a coral dot with a white ring.
    pub you: Rgba,
    pub you_ring: Rgba,
    /// Others: white dots with a dark outline.
    pub others: Rgba,
    pub others_ring: Rgba,
    /// A door that leads somewhere.
    pub door: Rgba,
}

/// Everything that makes a region look like itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    pub floor: FloorColors,
    pub objects: ObjectColors,
    pub minimap: MinimapColors,
}

/// The lobby plaza and its buildings, from the approved references.
pub const PLAZA: Region = Region {
    floor: FloorColors {
        grass: [
            Rgba::hex(0x6cad52),
            Rgba::hex(0x68a84e),
            Rgba::hex(0x64a24a),
        ],
        tuft: [Rgba::hex(0x5a9442), Rgba::hex(0x86c468)],
        stem: Rgba::hex(0x3f7d3a),
        petals: [
            Rgba::hex(0xf4d35e),
            Rgba::hex(0xe86a92),
            Rgba::hex(0xffffff),
        ],
        path: [Rgba::hex(0xc9b48c), Rgba::hex(0xc4ae86)],
        path_speck: [Rgba::hex(0xa8946c), Rgba::hex(0xdccba6)],
        mortar: Rgba::hex(0x9e9686),
        stones: [
            Rgba::hex(0xd6cfc0),
            Rgba::hex(0xc8c0b0),
            Rgba::hex(0xbdb5a4),
        ],
        stone_edge: Rgba::hex(0xe6e0d3),
        sand: [Rgba::hex(0xe2cf9a), Rgba::hex(0xdfcb95)],
        sand_speck: Rgba::hex(0xcdb882),
        water: [Rgba::hex(0x4f9fd0), Rgba::hex(0x3f86b8)],
        glint: Rgba::hex(0x8fcbe8),
        foam: Rgba::hex(0xd6f2fc),
        planks: [Rgba::hex(0xa87c52), Rgba::hex(0xb08458)],
        plank_seam: Rgba::hex(0x8a6440),
        plank_edge: Rgba::hex(0xc49a6c),
        room_planks: [Rgba::hex(0xdcc6a0), Rgba::hex(0xd6bf98)],
        room_seam: Rgba::hex(0xc3ab84),
        room_joint: Rgba::hex(0xbfa67e),
        room_edge: Rgba::hex(0xe9dbbd),
        soil: [Rgba::hex(0x8a5a3a), Rgba::hex(0x84553a)],
        furrow: Rgba::hex(0x6a4129),
        ridge: Rgba::hex(0xa5714c),
        slab_earth: Rgba::hex(0x7a5a3a),
        slab_water: Rgba::hex(0x2e6a92),
        slab_room: Rgba::hex(0x9a7c58),
    },
    objects: ObjectColors {
        wood: Rgba::hex(0xc98d55),
        wood_dark: Rgba::hex(0x9c6a3e),
        wood_deep: Rgba::hex(0x6b4a2f),
        bark: Rgba::hex(0x7a5235),
        metal: Rgba::hex(0x3a3040),
        stone: Rgba::hex(0xcfc7b8),
        porch: Rgba::hex(0xb9b1a2),
        porch_top: Rgba::hex(0xd2cabb),
        porch_seam: Rgba::hex(0xa9a192),
        door_mat: Rgba::hex(0x7a5c44),
        door_mat_top: Rgba::hex(0x8a6a50),
        plinth: Rgba::hex(0xa39b8b),
        step: Rgba::hex(0x8a8272),
        step_top: Rgba::hex(0xb4ac9c),
        frame: Rgba::hex(0xf4efe4),
        frame_side: Rgba::hex(0xe4ddd0),
        glass: Rgba::hex(0x8ec5e8),
        glass_lit: Rgba::hex(0xffd98a),
        door_frame: Rgba::hex(0x5a3a22),
        door: Rgba::hex(0x8a6040),
        brass: Rgba::hex(0xe0b040),
        chimney: Rgba::hex(0xa8503a),
        chimney_cap: Rgba::hex(0x7f3324),
        lamp: Rgba::hex(0xf6dfa8),
        lamp_top: Rgba::hex(0xfff5d6),
        leaves: [
            Rgba::hex(0x2f6b34),
            Rgba::hex(0x3f8a3f),
            Rgba::hex(0x4f9a4a),
            Rgba::hex(0x6fbf5c),
        ],
        canopy_edge: Rgba::hex(0x1f4a24),
        pine: [
            Rgba::hex(0x2b5e3a),
            Rgba::hex(0x336d42),
            Rgba::hex(0x3e7f4c),
            Rgba::hex(0x4f9058),
        ],
        pine_edge: Rgba::hex(0x1f4428),
        ground_shadow: Rgba::BLACK.alpha(51),
        pool: Rgba::hex(0x4f9fd0),
        jet: Rgba::hex(0xd6f2fc),
        fence: Rgba::hex(0xefe6d2),
        fence_top: Rgba::hex(0xfffaf0),
        fence_cap: Rgba::hex(0xcfc5ad),
        bed: Rgba::hex(0x8a6040),
        bed_top: Rgba::hex(0x5a3d26),
        paper: Rgba::hex(0xf4efe4),
        brights: [
            Rgba::hex(0xd9534f),
            Rgba::hex(0x5b8cc0),
            Rgba::hex(0xe0b040),
            Rgba::hex(0x6aa84f),
        ],
        red: Rgba::hex(0xd9645a),
        red_leg: Rgba::hex(0x7a3a32),
        fabric: Rgba::hex(0x6f9fd6),
        fabric_dark: Rgba::hex(0x5a88c2),
        cushion: Rgba::hex(0x86b2e2),
        screen: Rgba::hex(0x16202c),
        screen_lit: [
            Rgba::hex(0x6aa84f),
            Rgba::hex(0xe07b39),
            Rgba::hex(0x8ec5e8),
            Rgba::hex(0xf4d35e),
        ],
        clay: Rgba::hex(0xc96f42),
        clay_rim: Rgba::hex(0xa85a33),
        plant: [
            Rgba::hex(0x3f7d3a),
            Rgba::hex(0x4f8f45),
            Rgba::hex(0x5aa04e),
            Rgba::hex(0x7cc06a),
        ],
        plant_edge: Rgba::hex(0x24502a),
        rug: [
            Rgba::hex(0xa8404d),
            Rgba::hex(0xc45a64),
            Rgba::hex(0xb0434f),
        ],
        ripple: Rgba::hex(0xc8ecfa),
        canopy_edge_top: Rgba::hex(0x2a5a2a),
        glass_top: Rgba::hex(0xb9ddf2),
        wood_light: Rgba::hex(0xb07a48),
        leg_dark: Rgba::hex(0x4a321c),
        shelf: Rgba::hex(0x8a5a36),
        shelf_top: Rgba::hex(0xa06c44),
        books: [
            Rgba::hex(0xd9534f),
            Rgba::hex(0x5b8cc0),
            Rgba::hex(0xe0b040),
            Rgba::hex(0x6aa84f),
            Rgba::hex(0x9b59b6),
            Rgba::hex(0xf4efe4),
            Rgba::hex(0xe07b39),
        ],
        office: Rgba::hex(0x5a5068),
        office_top: Rgba::hex(0x6a6078),
        monitor_top: Rgba::hex(0x4a4256),
        keys: Rgba::hex(0xcfc8dc),
        paper_line: Rgba::hex(0xb8ae9c),
        board_top: Rgba::hex(0xa07656),
        room_wall_north: Rgba::hex(0xa8c8be),
        room_wall_west: Rgba::hex(0xbcd8cf),
        room_wall_top: Rgba::hex(0xf2ead9),
        room_panel_north: Rgba::hex(0x9dbfb4),
        room_panel_west: Rgba::hex(0x7f9f95),
        skirting_north: Rgba::hex(0x8a6a4a),
        skirting_west: Rgba::hex(0x6f553b),
        rail_north: Rgba::hex(0xf2ead9),
        rail_west: Rgba::hex(0xd8cfbd),
        chalkboard: Rgba::hex(0x2f5a43),
        chalk: Rgba::hex(0xe8efe6),
        curtain: Rgba::hex(0xc4524a),
        sky_night: [Rgba::hex(0x26305c), Rgba::hex(0x36427a)],
        star: Rgba::hex(0xfff6c8),
        poster: [
            Rgba::hex(0xe07b39),
            Rgba::hex(0xf09a55),
            Rgba::hex(0xfff1df),
        ],
        doorway: [Rgba::hex(0x2a2030), Rgba::hex(0x3a2e40)],
    },
    minimap: MinimapColors {
        grass: Rgba::hex(0x68a84e),
        path: Rgba::hex(0xd8c49a),
        cobble: Rgba::hex(0xcfc7b8),
        sand: Rgba::hex(0xe2cf9a),
        water: Rgba::hex(0x4f9fd0),
        planks: Rgba::hex(0xa87a52),
        soil: Rgba::hex(0x8a5a3a),
        other: Rgba::hex(0x5a5068),
        you: Rgba::hex(0xff5a4f),
        you_ring: Rgba::WHITE,
        others: Rgba::WHITE,
        others_ring: Rgba::hex(0x1d1a24),
        door: Rgba::hex(0xffd75e),
    },
};

/// The walls, roof and door of each building look on the plaza (the
/// `BUILDINGS` table of the approved layout). `variant` is the map's
/// `variant=` for small houses.
pub fn building_colors(kind: ObjectKind, variant: Option<&str>) -> BuildingColors {
    let door = Rgba::hex(0x8a6040);
    let (wall, roof, door) = match (kind, variant) {
        (ObjectKind::BuildingStudyRoom, _) => (0xeadbc4, 0xc0573e, door),
        (ObjectKind::BuildingCafe, _) => (0xf3e9d6, 0x3f7fb6, Rgba::hex(0x3f7fb6)),
        (ObjectKind::BuildingLibrary, _) => (0xddd3ea, 0x7a55d6, door),
        (ObjectKind::BuildingArena, _) => (0xd8d0c2, 0x9a3f3a, Rgba::hex(0x6b3a2a)),
        (_, Some("green")) => (0xe2ecd8, 0x5a8f4a, door),
        (_, Some("rose")) => (0xf4e4e4, 0xc0485a, door),
        // The orange house, and the default for any other look.
        _ => (0xf0e0d0, 0xd07a3a, door),
    };
    BuildingColors {
        wall: Rgba::hex(wall),
        roof: Rgba::hex(roof),
        door,
    }
}

/// The minimap colour of an object kind (HUD sheet, choice 2); `None` for
/// the pieces it leaves out (wall pieces, the room's door) and for
/// buildings, which show their roof (`building_colors`).
pub fn minimap_object(kind: ObjectKind) -> Option<Rgba> {
    // Book ch. 6 (match): every kind is named, so a new kind on the sheet
    // does not compile until it gets a colour here.
    let hex = match kind {
        ObjectKind::Tree => 0x2f6b34,
        ObjectKind::Fountain => 0x8fcbe8,
        ObjectKind::Bench => 0x9c6a3e,
        ObjectKind::ChairWood => 0xd9645a,
        ObjectKind::Sofa => 0x6f9fd6,
        ObjectKind::Fence => 0xefe6d2,
        ObjectKind::LampPost => 0x3a3040,
        ObjectKind::Signpost | ObjectKind::NoticeBoard => 0x7a5235,
        ObjectKind::FlowerBed => 0xe86a92,
        ObjectKind::DeskStudy | ObjectKind::TableStudy => 0x6b4a2f,
        ObjectKind::Bookshelf => 0x4a2f1e,
        ObjectKind::FloorLamp => 0xf6dfa8,
        ObjectKind::PlantPot => 0x3f7d3a,
        ObjectKind::Rug => 0xb0434f,
        ObjectKind::DeskComputer | ObjectKind::ChairOffice | ObjectKind::TvStand => 0x5a5068,
        ObjectKind::BuildingStudyRoom
        | ObjectKind::BuildingCafe
        | ObjectKind::BuildingLibrary
        | ObjectKind::BuildingArena
        | ObjectKind::HouseSmall
        | ObjectKind::DoorInterior
        | ObjectKind::Blackboard
        | ObjectKind::Window
        | ObjectKind::Poster => return None,
    };
    Some(Rgba::hex(hex))
}

/// The full set of colours the client draws with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub floor: FloorColors,
    pub objects: ObjectColors,
    pub minimap: MinimapColors,
    /// The dark ink of outlines, the background and the markers.
    pub ink: Rgba,
    /// Warm light: the click marker.
    pub light: Rgba,
    /// The red of the "can't go there" marker.
    pub accent: Rgba,
    /// The characters' colours.
    pub character: CharacterPalette,
    /// The layer of life: ambient creatures, water, weather and night.
    pub life: LifeColors,
}

/// The colours of the layer of life (spec 11): the ambient creatures and
/// weather of `vida(...)` in `cena-32x32.html`, and the night light of
/// `iso-village.html` (the night shade itself is `night::SHADE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LifeColors {
    /// Chimney smoke, and the shadow on each puff's lower right side; the
    /// puffs fade out as they rise.
    pub smoke: Rgba,
    pub smoke_shadow: Rgba,
    /// Butterfly wings, one colour per butterfly.
    pub wings: [Rgba; 3],
    /// Falling leaves: a dry one and a green one.
    pub leaves: [Rgba; 2],
    /// The jumping fish.
    pub fish: Rgba,
    /// Water sparkles and the fish's splash.
    pub sparkle: Rgba,
    /// A bird's V of wings, a soft dark rather than black.
    pub bird: Rgba,
    /// The soft shadow a bird casts on the ground.
    pub bird_shadow: Rgba,
    /// Cloud shadows drifting over the map. Faint: a shadow stacks five
    /// rings of it, darkest in the middle.
    pub cloud_shadow: Rgba,
    /// The warm halo around a lamp at night, added to the scene (one of
    /// its five stacked rings).
    pub lamp_halo: Rgba,
    /// The halo around a lit window at night.
    pub window_halo: Rgba,
}

pub const LIFE: LifeColors = LifeColors {
    smoke: Rgba::hex(0xf0f0f4),
    smoke_shadow: Rgba::hex(0xb4b2c0),
    wings: [
        Rgba::hex(0xf2d14a),
        Rgba::hex(0xf6b6c8),
        Rgba::hex(0x9fd3ff),
    ],
    leaves: [Rgba::hex(0xc9a24a), Rgba::hex(0x7cc06a)],
    fish: Rgba::hex(0xc9d6e0),
    sparkle: Rgba::WHITE,
    bird: Rgba::hex(0x2e2a3a),
    bird_shadow: Rgba::BLACK.alpha(36),
    cloud_shadow: Rgba::hex(0x141e3c).alpha(5),
    // The reference's warm light, rgba(255, 190, 110): five stacked rings
    // build up to about half strength in the middle, as its gradient.
    lamp_halo: Rgba::hex(0xffbe6e).alpha(30),
    window_halo: Rgba::hex(0xffbe6e).alpha(30),
};

/// The colours of the isometric characters (spec 11, `iso-village.html`).
/// A `Look` from the server picks one entry
/// of each list by index; the lengths match the counts in
/// `lambdaria_shared::protocol::Look` (a test checks it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharacterPalette {
    /// Lightest first, as `Look::skin` expects.
    pub skins: [Rgba; 8],
    /// Black, browns, auburn, blond and grey. The beard uses it too.
    pub hairs: [Rgba; 6],
    pub shirts: [Rgba; 8],
    pub pants: Rgba,
    pub shoes: Rgba,
    /// The light sole under each shoe.
    pub sole: Rgba,
    /// Dot eyes: the pupil and the lash line.
    pub eye: Rgba,
    /// The white of the eyes.
    pub eye_white: Rgba,
    /// The highlight in each eye.
    pub eye_glint: Rgba,
    /// Mixed into the skin for the blush on the cheeks.
    pub blush: Rgba,
    /// Mixed into the skin for the small smile.
    pub mouth: Rgba,
    /// The frame of the glasses.
    pub glasses: Rgba,
    /// The 1-pixel outline around the whole character.
    pub outline: Rgba,
    /// The soft shadow on the ground under the feet.
    pub ground_shadow: Rgba,
    /// The pill behind a name, your own name's pill, and the name itself.
    pub name_backing: Rgba,
    pub name_you: Rgba,
    pub name_text: Rgba,
    /// The thin line from a moved name to its player's head.
    pub name_leader: Rgba,
}

pub const CHARACTERS: CharacterPalette = CharacterPalette {
    skins: [
        Rgba::hex(0xf3d3b0),
        Rgba::hex(0xf1c7a0),
        Rgba::hex(0xe8b48c),
        Rgba::hex(0xd9a07a),
        Rgba::hex(0xc58c63),
        Rgba::hex(0xa8724c),
        Rgba::hex(0x8d5a3b),
        Rgba::hex(0x6e4630),
    ],
    hairs: [
        Rgba::hex(0x1a1a1a),
        Rgba::hex(0x3b2416),
        Rgba::hex(0x5a3a22),
        Rgba::hex(0x8a3a22),
        Rgba::hex(0xd9a441),
        Rgba::hex(0xc9c4ba),
    ],
    shirts: [
        Rgba::hex(0xe2574c),
        Rgba::hex(0x4f8fe0),
        Rgba::hex(0x55b37a),
        Rgba::hex(0x9a6ad6),
        Rgba::hex(0xe0a03a),
        Rgba::hex(0x3a7a9a),
        Rgba::hex(0xc8312a),
        Rgba::hex(0xf0ece0),
    ],
    pants: Rgba::hex(0x34426a),
    shoes: Rgba::hex(0x4a3428),
    sole: Rgba::hex(0xece6da),
    eye: Rgba::hex(0x231c22),
    eye_white: Rgba::hex(0xfbf8f2),
    eye_glint: Rgba::WHITE,
    blush: Rgba::hex(0xe8606a),
    mouth: Rgba::hex(0x7a2a30),
    glasses: Rgba::hex(0x2a2430),
    outline: Rgba::hex(0x1d1a24),
    ground_shadow: Rgba::BLACK.alpha(64),
    // The approved HUD reference: rgba(20, 16, 28, 0.78) and #d9534f.
    name_backing: Rgba::hex(0x14101c).alpha(199),
    name_you: Rgba::hex(0xd9534f),
    name_text: Rgba::WHITE,
    name_leader: Rgba::WHITE.alpha(128),
};

impl Palette {
    /// The full palette of a region.
    pub fn new(region: Region) -> Palette {
        Palette {
            floor: region.floor,
            objects: region.objects,
            minimap: region.minimap,
            ink: Rgba::hex(0x1d1a24),
            light: Rgba::hex(0xfff3c4),
            accent: Rgba::hex(0xc8312a),
            character: CHARACTERS,
            life: LIFE,
        }
    }

    pub fn plaza() -> Palette {
        Palette::new(PLAZA)
    }
}
