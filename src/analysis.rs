use std::{collections::HashSet, path::Path};

use anyhow::Result;
use libks::{ScreenCoord, map_bin::{AssetIds, LayerData, ScreenData, Tile, parse_map_file}};

use crate::bank_data::*;

pub struct LevelMetrics {
    pub n_screens: usize,
    pub n_unique: usize,
    pub n_empty: usize,
    pub n_no_gameplay: usize,
}

pub struct ScreenMetrics {
    pos: ScreenCoord,
    is_empty: bool,
    is_unique: bool,
    has_background_tiles: bool,
    has_collision_tiles: bool,
    has_objects: bool,
    has_liquids: bool,
    has_solid_objects: bool,
    has_interactive_objects: bool,
    has_harmful_objects: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ScreenSignature<'a> {
    layers: &'a [LayerData; 8],
    assets: &'a AssetIds,
}

impl<'a> From<&'a ScreenData> for ScreenSignature<'a> {
    fn from(value: &'a ScreenData) -> Self {
        Self {
            layers: &value.layers,
            assets: &value.assets,
        }
    }
}

pub fn quick_count_file(path: &Path) -> Result<usize> {
    let screens = parse_map_file(path)?;
    Ok(screens.len())
}

pub fn detailed_count_file(path: &Path) -> Result<LevelMetrics> {
    let screens = parse_map_file(path)?;
    let metrics = detailed_count_screen_data(&screens);
    Ok(metrics)
}

pub fn detailed_count_screen_data(screens: &[ScreenData]) -> LevelMetrics {
    let mut unique = HashSet::<ScreenSignature>::new();
    let mut n_empty = 0;
    let mut n_no_gameplay = 0;
    
    for screen in screens {
        let signature = ScreenSignature::from(screen);
        let is_unique = unique.insert(signature);
        
        let screen_metrics = calc_screen_metrics(screen, is_unique);
        if screen_metrics.is_empty {
            n_empty += 1;
        }
        if !(screen_metrics.has_collision_tiles
            || screen_metrics.has_solid_objects
            || screen_metrics.has_interactive_objects
            || screen_metrics.has_harmful_objects)
        {
            n_no_gameplay += 1;
        }
    }
    
    LevelMetrics {
        n_screens: screens.len(),
        n_unique: unique.len(),
        n_empty,
        n_no_gameplay,
    }
}

fn calc_screen_metrics(screen: &ScreenData, is_unique: bool) -> ScreenMetrics {
    let background_layers = &screen.layers[..3];
    let collision_layer = &screen.layers[3];
    let object_layers = &screen.layers[4..];
    
    let has_background_tiles = background_layers
        .iter()
        .flat_map(|layer| layer.0.iter())
        .any(|tile| tile.1 > 0);
    
    let has_collision_tiles = collision_layer.0
        .iter()
        .any(|tile| tile.1 > 0);
    
    let mut has_objects = false;
    let mut has_solid_objects = false;
    let mut has_interactive_objects = false;
    let mut has_harmful_objects = false;
    let mut has_liquids = false;
    
    for tile in object_layers.iter()
        .flat_map(|layer| layer.0.iter())
    {
        let kind = classify_object(tile);
        if kind == ObjectKind::None {
            continue;
        }
        
        has_objects = true;
        
        match kind {
            ObjectKind::None => {},
            ObjectKind::Solid => has_solid_objects = true,
            ObjectKind::Interactive => has_interactive_objects = true,
            ObjectKind::Harmful => has_harmful_objects = true,
            ObjectKind::Liquid => has_liquids = true,
            ObjectKind::Custom => {},
            ObjectKind::Other => {},
        }
    }
    
    ScreenMetrics {
        pos: screen.position,
        is_empty: !(has_background_tiles || has_collision_tiles || has_objects),
        is_unique,
        has_background_tiles,
        has_collision_tiles,
        has_objects,
        has_liquids,
        has_solid_objects,
        has_interactive_objects,
        has_harmful_objects,
    }
}

fn classify_object(tile: &Tile) -> ObjectKind {
    match tile {
        Tile(0, i @ 1..BANK0_LEN) => BANK0[*i as usize],
        Tile(0, 247) => ObjectKind::Other,
        Tile(0, 248..=255) => ObjectKind::Interactive,
        Tile(1, 1..=24) => ObjectKind::Liquid,
        Tile(1, 25..BANK1_LEN) => ObjectKind::Other,
        Tile(2, i @ 1..BANK2_LEN) => BANK2[*i as usize],
        Tile(3, i @ 1..BANK3_LEN) => BANK3[*i as usize],
        Tile(4, 1..BANK4_LEN) => ObjectKind::Harmful,
        Tile(5, 1) => ObjectKind::Harmful,
        Tile(5, 2..BANK5_LEN) => ObjectKind::Other,
        Tile(6, 1..BANK6_LEN) => ObjectKind::Harmful,
        Tile(7, 1..BANK7_LEN) => ObjectKind::Other,
        Tile(8, 1..=16) => ObjectKind::Other,
        Tile(8, 17) => ObjectKind::Harmful,
        Tile(9, 1..BANK9_LEN) => ObjectKind::Harmful,
        Tile(10, 1..=8) => ObjectKind::Harmful,
        Tile(10, 9..BANK10_LEN) => ObjectKind::Other,
        Tile(11, i @ 1..BANK11_LEN) => BANK11[*i as usize],
        Tile(12, i @ 1..BANK12_LEN) => BANK12[*i as usize],
        Tile(13, 1..BANK13_LEN) => ObjectKind::Harmful,
        Tile(14, i @ 1..BANK14_LEN) => BANK14[*i as usize],
        Tile(15, i @ 1..BANK15_LEN) => BANK15[*i as usize],
        Tile(16, i @ 1..BANK16_LEN) => BANK16[*i as usize],
        Tile(17, i @ 1..BANK17_LEN) => BANK17[*i as usize],
        Tile(18, i @ 1..BANK18_LEN) => BANK18[*i as usize],
        Tile(19, 1..BANK19_LEN) => ObjectKind::Interactive,
        Tile(254..=255, _) => ObjectKind::Custom,
        _ => ObjectKind::None,
    }
}
