// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A material read from a game and one looked up in a table are the same, and what Chroma takes.

use gamut::{wuwa, zzz, Fault, Stated, Table};
use serde_json::json;

#[test]
fn a_layout_matches_only_whole_ordered_ranges() {
    let mut character = gamut::Character::default();
    character.wear("3-6", [Some(8), None]);
    let ranges = [[0, 3], [3, 6]];
    let layout = character.layout(&ranges).unwrap();
    assert_eq!(layout.material(0), Some(&8));
    assert_eq!(layout.material(1), None);
    assert_eq!(layout.material(2), None);
    assert!(character.layout(&[]).is_none());
    assert!(character.layout(&ranges[..1]).is_none());
    for bad in [[[0, 6], [6, 3]], [[0, 3], [2, 6]], [[0, 3], [4, 6]], [[3, 6], [0, 3]]] {
        assert!(character.layout(&bad).is_none());
    }
    character.wear("3-0", [None, None]);
    character.wear("4294967295-1", [None, None]);
    assert!(character.layout(&[[0, 3], [3, 0]]).is_none());
    assert!(character.layout(&[[0, u32::MAX], [u32::MAX, 1]]).is_none());
    character.meshes.insert("3-6".into(), vec![1]);
    assert!(character.layout(&ranges).is_none());
    character.meshes.insert("3-6".into(), vec![1, 2]);
    assert!(character.layout(&ranges).is_none());
}

fn stated(numbers: &[(&str, f32)], colours: &[(&str, [f32; 3])]) -> Stated {
    let mut stated = Stated::default();
    stated.numbers.extend(numbers.iter().map(|(name, number)| (name.to_string(), *number)));
    stated.colours.extend(colours.iter().map(|(name, [r, g, b])| (name.to_string(), [*r, *g, *b, 1.0])));
    stated
}

// Between two colours of eight bits. A material read from a game is rounded as a table is.
const GREY: [f32; 3] = [0.5012; 3];
const WHITE: [f32; 3] = [1.0; 3];

fn body(more: &[(&str, f32)]) -> zzz::Material {
    let numbers = [&[("_SkinMatId", 1.0), ("_ToonSpecular", 0.02), ("_ToonSpecular2", 0.01), ("_ModelSize", 5.0), ("_ModelSize2", 1.0)], more].concat();
    let colours = [("_ShadowColor", GREY), ("_ShadowColor2", WHITE), ("_ShallowColor", WHITE), ("_ShallowColor2", WHITE), ("_EmissionColor", [2.0, 0.0, 0.0]), ("_EmissionColor2", [0.0; 3])];
    zzz::Material::of(&stated(&numbers, &colours)).unwrap()
}

#[test]
fn a_zzz_material_reaches_chroma_in_linear_light_with_an_entry_for_each_slot() {
    let shade = 0.2159_f32;
    assert_eq!(
        serde_json::to_value(body(&[])).unwrap(),
        json!({ "skin": 1, "shadow": [[shade, shade, shade], WHITE, WHITE, WHITE, WHITE], "shallow": [WHITE, WHITE, WHITE, WHITE, WHITE], "size": [10.0, 1.0, 1.0, 1.0, 1.0] }),
    );
    // Chroma takes null as no skin, and a missing field as skin to estimate.
    assert_eq!(serde_json::to_value(body(&[("_SkinMatId", 5.0)])).unwrap()["skin"], json!(null));
}

#[test]
fn a_glow_is_left_out_where_reflections_share_its_mask() {
    assert!(body(&[("_Emission", 1.0)]).emission.is_some());
    assert!(body(&[("_Emission", 1.0), ("_MatCap", 1.0), ("_UseMatCapMask", 1.0)]).emission.is_none());
}

#[test]
fn a_material_of_another_kind_is_none() {
    assert!(zzz::Material::of(&Stated::default()).is_none());
    assert!(wuwa::Material::of(&Stated::default(), None).is_none());
}

#[test]
fn a_table_is_short_and_gives_back_what_it_was_made_of() {
    let mut table = Table::default();
    let one = table.characters.entry("one".to_string()).or_default();
    let (plain, bare) = (body(&[("_Emission", 1.0)]), body(&[("_SkinMatId", 5.0)]));
    one.wear("30-6-9", [Some(plain.clone()), None, Some(bare.clone())]);
    one.wear("30", [Some(plain.clone())]);
    // An outfit can share a mesh. The first stays.
    one.wear("30", [Some(body(&[("_Metallic", 0.0)]))]);
    let text = table.text().unwrap();
    assert_eq!(text, "version = 1\ngame = \"zzz\"\n\n[character.one.meshes]\n30 = [1]\n30-6-9 = [1, 0, 2]\n\n\
        [[character.one.material]]\nskin = 1\nshadow = [\"#808080\", \"#ffffff\"]\nshallow = [\"#ffffff\"]\nsize = [10.0, 1.0]\nemission = [[2.0, 0.0, 0.0], \"#000000\"]\n\n\
        [[character.one.material]]\nshadow = [\"#808080\", \"#ffffff\"]\nshallow = [\"#ffffff\"]\nsize = [10.0, 1.0]\n");

    let read = Table::<zzz::Material>::read(&text).unwrap();
    assert_eq!(read, table);
    assert_eq!(read.material("one", "30-6-9", 0, 30), Some(&plain));
    assert_eq!(read.material("one", "30-6-9", 36, 9), Some(&bare));
    for (mesh, first, count) in [("30-6-9", 30, 6), ("30-6-9", 0, 9), ("9", 0, 9)] {
        assert_eq!(read.material("one", mesh, first, count), None);
    }
}

#[test]
fn a_wuwa_material_goes_through_the_same_table() {
    let colours = [("SubsurfaceColor", [0.5973, 0.0, 1.0]), ("SkinSubsurfaceColor", [0.9387, 0.6038, 0.4072])];
    let own = stated(&[("UseSkinMask_DYN", 1.0)], &colours);
    let outline = stated(&[("OutlineClipWidth", 1.5)], &[("OutlineColor", [0.0212, 0.0, 0.0])]);
    let material = wuwa::Material::of(&own, Some(&outline)).unwrap();
    // Cloth states a skin colour that it does not draw. What states none is no cloth.
    assert_eq!(wuwa::Material::of(&stated(&[], &colours), None).unwrap().skin, None);
    assert!(wuwa::Material::of(&stated(&[], &colours[..1]), None).is_none());

    let bright = |colour| wuwa::Material::of(&stated(&[("UseSkinMask_DYN", 1.0)], &[("SubsurfaceColor", colour), ("SkinSubsurfaceColor", colour)]), None);
    let mut table = Table::default();
    table.characters.entry("two".to_string()).or_default().wear("12", [Some(material.clone())]);
    // Past white, and only so before it is rounded.
    table.characters.entry("two".to_string()).or_default().wear("6-3", [bright([2.0; 3]), bright([1.00001, 0.5, 0.5])]);
    let text = table.text().unwrap();
    assert!(text.contains("scattering = \"#cb00ff\"\nskin = \"#f8ccab\"\noutline = { colour = \"#280000\", width = 1.5 }\n"), "{text}");
    assert_eq!(Table::read(&text), Ok(table));
}

#[test]
fn a_table_of_another_version_or_game_says_so() {
    let read = Table::<zzz::Material>::read;
    assert!(matches!(read("version = 2\ngame = \"zzz\"\nother = 1"), Err(Fault::Version(2))));
    assert!(matches!(read("version = 1\ngame = \"wuwa\""), Err(Fault::Game(game)) if game == "wuwa"));
    assert!(matches!(read("version = 1\ngame = \"zzz\"\nother = 1"), Err(Fault::Malformed(_))));
}

#[test]
fn a_number_that_no_renderer_can_use_is_not_passed_on() {
    let odd = body(&[("_Metallic", -1.0), ("_AlbedoSmoothness", f32::NAN), ("_ToonSpecular", 1e30), ("_ModelSize", 1e30)]);
    assert_eq!((odd.metallic, odd.softness, odd.size), (None, None, None));
    let colours = [("SubsurfaceColor", [f32::NAN, 1.0, 1.0]), ("SkinSubsurfaceColor", WHITE)];
    assert!(wuwa::Material::of(&stated(&[], &colours), None).is_none());
}

#[test]
fn a_table_that_would_mislead_is_refused() {
    let table = |name: &str, mesh: &str, material: &str| {
        let text = format!("version = 1\ngame = \"zzz\"\n[character.{name}.meshes]\n{mesh}\n[[character.{name}.material]]\nshadow = [\"#ffffff\"]\nshallow = [\"#ffffff\"]\n{material}\n");
        Table::<zzz::Material>::read(&text)
    };
    assert!(table("one", "9-3 = [1, 0]", "skin = 4").is_ok());
    for mesh in ["9-3 = [1]", "9 = [2]", "foo = [1]", "+9 = [1]", "4294967295-2 = [1, 1]"] {
        assert!(matches!(table("one", mesh, ""), Err(Fault::Malformed(_))), "{mesh}");
    }
    for material in ["skin = 5", "sofness = [0.1]", "softness = [-0.1]", "softness = [nan]", "metallic = inf", "line = [\"#+fffff\"]", "line = [[-1.0, 0.0, 0.0]]"] {
        assert!(matches!(table("one", "9 = [1]", material), Err(Fault::Malformed(_))), "{material}");
    }
    assert!(matches!(table("\"a b\"", "9 = [1]", ""), Err(Fault::Malformed(_))));

    // A character can have no material, and a table made in code is held to the same.
    let mut made = Table::<zzz::Material>::default();
    made.characters.entry("one".to_string()).or_default().wear("9", [None]);
    assert_eq!(Table::read(&made.text().unwrap()), Ok(made.clone()));
    made.characters.entry("a b".to_string()).or_default();
    assert!(made.text().is_err());
}
