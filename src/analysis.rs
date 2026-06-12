use std::{collections::{HashMap, HashSet}, fmt, path::Path, str::FromStr};

use anyhow::Result;
use libks::{map_bin::{AssetIds, LayerData, ScreenData, Tile, parse_map_file}, world_ini::load_ini};
use libks_ini::edit::{Ini, LogicalSection};

use crate::bank_data::*;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LevelMetrics {
    pub total: LevelMetricsSet,
    pub unique: LevelMetricsSet,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LevelMetricsSet {
    pub n_total: usize,
    pub n_empty: usize,
    pub n_nonempty: usize,
    pub n_interactive: usize,
    pub n_noninteractive: usize,
    pub n_collision: usize,
    pub n_collisionless: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    Total,
    Empty,
    Nonempty,
    Interactive,
    Noninteractive,
    Collision,
    Collisionless,
}

impl Metric {
    pub fn display(&self) -> &'static str {
        match self {
            Metric::Total => "Total",
            Metric::Empty => "Empty",
            Metric::Nonempty => "Nonempty",
            Metric::Interactive => "Interactive",
            Metric::Noninteractive => "Noninteractive",
            Metric::Collision => "Collision",
            Metric::Collisionless => "Collisionless",
        }
    }
    
    pub fn invert(&mut self) {
        *self = self.inverted();
    }
    
    pub fn inverted(&self) -> Self {
        match self {
            Metric::Total => Metric::Total,
            Metric::Empty => Metric::Nonempty,
            Metric::Nonempty => Metric::Empty,
            Metric::Interactive => Metric::Noninteractive,
            Metric::Noninteractive => Metric::Interactive,
            Metric::Collision => Metric::Collisionless,
            Metric::Collisionless => Metric::Collision,
        }
    }
}

impl fmt::Display for Metric {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display())
    }
}

impl LevelMetricsSet {
    pub fn get(&self, metric: Metric) -> usize {
        match metric {
            Metric::Total => self.n_total,
            Metric::Empty => self.n_empty,
            Metric::Nonempty => self.n_nonempty,
            Metric::Interactive => self.n_interactive,
            Metric::Noninteractive => self.n_noninteractive,
            Metric::Collision => self.n_collision,
            Metric::Collisionless => self.n_collisionless,
        }
    }
}

impl LevelMetrics {
    pub fn get(&self, metric: Metric, unique: bool) -> usize {
        let metric_set = if unique { &self.unique } else { &self.total };
        metric_set.get(metric)
    }
}

struct ScreenMetrics {
    has_background_tiles: bool,
    has_collision_tiles: bool,
    has_objects: bool,
    has_liquids: bool,
    has_solid_objects: bool,
    has_interactive_objects: bool,
    has_harmful_objects: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Config {
    pub harmful_liquids_are_interactive: bool,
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

pub fn detailed_count_file(path: &Path, config: Config) -> Result<LevelMetrics> {
    let screens = parse_map_file(path)?;
    
    let ini_path = path.with_file_name("World.ini");
    let ocos =
        if ini_path.exists() {
            let ini = load_ini(&ini_path)?;
            parse_ocos(&ini)
        }
        else {
            std::collections::HashMap::new()
        };
    
    let metrics = detailed_count_screen_data(&screens, &ocos, config);
    Ok(metrics)
}

pub fn detailed_count_screen_data(
    screens: &[ScreenData],
    ocos: &HashMap<Tile, Tile>,
    config: Config
) -> LevelMetrics {
    let mut total = LevelMetricsSet::default();
    let mut unique = LevelMetricsSet::default();
    let mut screens_seen = HashSet::<ScreenSignature>::new();
    
    for screen in screens {
        let signature = ScreenSignature::from(screen);
        let is_unique = screens_seen.insert(signature);
        let screen_metrics = calc_screen_metrics(screen, ocos, &config);
        
        if screen_metrics.has_background_tiles
            || screen_metrics.has_collision_tiles
            || screen_metrics.has_objects
        {
            total.n_nonempty += 1;
            if is_unique { unique.n_nonempty += 1; }
        }
        else {
            total.n_empty += 1;
            if is_unique { unique.n_empty += 1; }
        }
        
        if screen_metrics.has_collision_tiles
            || screen_metrics.has_solid_objects
        {
            total.n_collision += 1;
            if is_unique { unique.n_collision += 1; }
        }
        else {
            total.n_collisionless += 1;
            if is_unique { unique.n_collisionless += 1; }
        }
        
        if screen_metrics.has_collision_tiles
            || screen_metrics.has_solid_objects
            || screen_metrics.has_interactive_objects
            || screen_metrics.has_harmful_objects
        {
            total.n_interactive += 1;
            if is_unique { unique.n_interactive += 1; }
        }
        else {
            total.n_noninteractive += 1;
            if is_unique { unique.n_noninteractive += 1; }
        }
    }
    
    total.n_total = screens.len();
    unique.n_total = screens_seen.len();
    
    LevelMetrics {
        total,
        unique,
    }
}

fn calc_screen_metrics(screen: &ScreenData, ocos: &HashMap<Tile, Tile>, config: &Config) -> ScreenMetrics {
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
        if tile.1 == 0 { continue; }
        
        let kind = classify_object(tile, ocos);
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
        has_background_tiles,
        has_collision_tiles,
        has_objects,
        has_liquids,
        has_solid_objects,
        has_interactive_objects,
        has_harmful_objects,
    }
}

fn classify_object(tile: &Tile, ocos: &HashMap<Tile, Tile>) -> ObjectKind {
    let effective_tile = ocos.get(tile).unwrap_or(tile);
    match effective_tile {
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

pub fn parse_ocos(ini: &Ini) -> HashMap<Tile, Tile> {
    let mut ocos = HashMap::new();
    
    // Bank 255
    for i in 1..=255 {
        let Some(section) = ini.section(&format!("custom object {i}"))
            else {
                continue
            };
        let Some((bank, object)) = parse_oco_bank_and_object(section)
            else { continue };
        let base_object = Tile(bank, object);
        if object_can_be_overridden(base_object) {
            ocos.insert(Tile(255, i), base_object);
        }
    }
    
    // Bank 254
    for i in 1..=255 {
        let Some(section) = ini.section(&format!("custom object b{i}"))
            else { continue };
        let Some((bank, object)) = parse_oco_bank_and_object(section)
            else { continue };
        let base_object = Tile(bank, object);
        if object_can_be_overridden(base_object) {
            ocos.insert(Tile(254, i), base_object);
        }
    }
    
    ocos
}

fn parse_oco_bank_and_object(section: LogicalSection<'_>) -> Option<(u8, u8)> {
    let bank = parse_oco_bank(section.get("Bank").unwrap_or_default())?;
    let object = parse_oco_object(section.get("Object").unwrap_or_default());
    
    match object {
        0 => None,
        _ => Some((bank, object))
    }
}

fn parse_oco_bank(s: &str) -> Option<u8> {
    use crate::convert::{ini_parse_number, Number};
    match ini_parse_number(s) {
        // Integers are valid in the range [0, 255]
        Number::Int(val_i32) => match u8::try_from(val_i32) {
            Ok(val_u8) => Some(val_u8),
            Err(_) => None,
        },
        // Doubles are valid if they are integers in the range [0, 255]
        Number::Double(val_f64) => {
            if is_valid_u8(val_f64) {
                Some(val_f64 as u8)
            }
            else {
                None
            }
        }
    }
}

fn parse_oco_object(s: &str) -> u8 {
    use crate::convert::{ini_parse_number, mmf_double_to_str, Number};
    match ini_parse_number(s) {
        // Integers are valid in the range [0, 255]
        Number::Int(val_i32) => u8::try_from(val_i32).unwrap_or(0),
        // Doubles are valid if they are integers in the range [0, 255],
        // or at least appear to be when converted to string
        Number::Double(val_f64) => {
            if is_valid_u8(val_f64) {
                val_f64 as u8
            }
            else {
                let val_s = mmf_double_to_str(val_f64);
                u8::from_str(&val_s).unwrap_or(0)
            }
        }
    }
}

fn is_valid_u8(value: f64) -> bool {
    value.trunc() == value
        && value >= 0.0
        && value <= 255.0
}

fn object_can_be_overridden(tile: Tile) -> bool {
    // Most objects can be overridden. Check for exceptions first
    if UNSUPPORTED_OCOS.contains(&tile) {
        return false;
    }
    
    // If it's not one of the exceptions, we just need to check that the object exists
    match tile {
        Tile( 0, 1..BANK0_LEN)  => true,
        Tile( 1, 1..BANK1_LEN)  => true,
        Tile( 2, 1..BANK2_LEN)  => true,
        Tile( 3, 1..BANK3_LEN)  => true,
        Tile( 4, 1..BANK4_LEN)  => true,
        Tile( 5, 1..BANK5_LEN)  => true,
        Tile( 6, 1..BANK6_LEN)  => true,
        Tile( 7, 1..BANK7_LEN)  => true,
        Tile( 8, 1..BANK8_LEN)  => true,
        Tile( 9, 1..BANK9_LEN)  => true,
        Tile(10, 1..BANK10_LEN) => true,
        Tile(11, 1..BANK11_LEN) => true,
        Tile(12, 1..BANK12_LEN) => true,
        Tile(13, 1..BANK13_LEN) => true,
        Tile(14, 1..BANK14_LEN) => true,
        Tile(15, 1..BANK15_LEN) => true,
        Tile(16, 1..BANK16_LEN) => true,
        Tile(17, 1..BANK17_LEN) => true,
        Tile(18, 1..BANK18_LEN) => true,
        Tile(19, 1..BANK19_LEN) => true,
        _ => false
    }
}
