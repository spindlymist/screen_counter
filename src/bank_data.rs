use std::{collections::HashSet, sync::LazyLock};

use libks::map_bin::Tile;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectKind {
    None,
    Solid,
    Interactive,
    Harmful,
    HarmfulSolid,
    LiquidSolid,
    LiquidHarmful,
    Custom,
    Other,
}

pub const BANK0_LEN: u8 = 50;
pub const BANK1_LEN: u8 = 28;
pub const BANK2_LEN: u8 = 33;
pub const BANK3_LEN: u8 = 45;
pub const BANK4_LEN: u8 = 23;
pub const BANK5_LEN: u8 = 4;
pub const BANK6_LEN: u8 = 18;
pub const BANK7_LEN: u8 = 18;
pub const BANK8_LEN: u8 = 18;
pub const BANK9_LEN: u8 = 6;
pub const BANK10_LEN: u8 = 14;
pub const BANK11_LEN: u8 = 12;
pub const BANK12_LEN: u8 = 22;
pub const BANK13_LEN: u8 = 15;
pub const BANK14_LEN: u8 = 25;
pub const BANK15_LEN: u8 = 39;
pub const BANK16_LEN: u8 = 31;
pub const BANK17_LEN: u8 = 13;
pub const BANK18_LEN: u8 = 7;
pub const BANK19_LEN: u8 = 200;

pub const BANK0: [ObjectKind; BANK0_LEN as usize] = [
    ObjectKind::None, // 0-0
    ObjectKind::Interactive, // 0-1
    ObjectKind::Interactive, // 0-2
    ObjectKind::Interactive, // 0-3
    ObjectKind::Interactive, // 0-4
    ObjectKind::Interactive, // 0-5
    ObjectKind::Interactive, // 0-6
    ObjectKind::Interactive, // 0-7
    ObjectKind::Interactive, // 0-8
    ObjectKind::Interactive, // 0-9
    ObjectKind::Interactive, // 0-10
    ObjectKind::Other, // 0-11
    ObjectKind::Other, // 0-12
    ObjectKind::Other, // 0-13
    ObjectKind::Interactive, // 0-14
    ObjectKind::Interactive, // 0-15
    ObjectKind::Interactive, // 0-16
    ObjectKind::Interactive, // 0-17
    ObjectKind::Interactive, // 0-18
    ObjectKind::Interactive, // 0-19
    ObjectKind::Other, // 0-20
    ObjectKind::Interactive, // 0-21
    ObjectKind::Interactive, // 0-22
    ObjectKind::Interactive, // 0-23
    ObjectKind::Interactive, // 0-24
    ObjectKind::Other, // 0-25
    ObjectKind::Interactive, // 0-26
    ObjectKind::Interactive, // 0-27
    ObjectKind::Interactive, // 0-28
    ObjectKind::Interactive, // 0-29
    ObjectKind::Interactive, // 0-30
    ObjectKind::Interactive, // 0-31
    ObjectKind::Interactive, // 0-32
    ObjectKind::Interactive, // 0-33
    ObjectKind::Interactive, // 0-34
    ObjectKind::Interactive, // 0-35
    ObjectKind::Other, // 0-36
    ObjectKind::Other, // 0-37
    ObjectKind::Other, // 0-38
    ObjectKind::Other, // 0-39
    ObjectKind::Other, // 0-40
    ObjectKind::Other, // 0-41
    ObjectKind::Other, // 0-42
    ObjectKind::Other, // 0-43
    ObjectKind::Other, // 0-44
    ObjectKind::Other, // 0-45
    ObjectKind::Other, // 0-46
    ObjectKind::Other, // 0-47
    ObjectKind::Other, // 0-48
    ObjectKind::Other, // 0-49
];

pub const BANK1: [ObjectKind; BANK1_LEN as usize] = [
    ObjectKind::None, // 2-0
    ObjectKind::LiquidHarmful, // 2-1
    ObjectKind::LiquidHarmful, // 2-2
    ObjectKind::Other, // 2-3
    ObjectKind::Other, // 2-4
    ObjectKind::LiquidHarmful, // 2-5
    ObjectKind::Other, // 2-6
    ObjectKind::LiquidSolid, // 2-7
    ObjectKind::LiquidSolid, // 2-8
    ObjectKind::LiquidSolid, // 2-9
    ObjectKind::LiquidHarmful, // 2-10
    ObjectKind::LiquidSolid, // 2-11
    ObjectKind::LiquidHarmful, // 2-12
    ObjectKind::Other, // 2-13
    ObjectKind::LiquidHarmful, // 2-14
    ObjectKind::Other, // 2-15
    ObjectKind::Other, // 2-16
    ObjectKind::LiquidSolid, // 2-17
    ObjectKind::Other, // 2-18
    ObjectKind::LiquidHarmful, // 2-19
    ObjectKind::Other, // 2-20
    ObjectKind::LiquidSolid, // 2-21
    ObjectKind::LiquidHarmful, // 2-22
    ObjectKind::Other, // 2-23
    ObjectKind::LiquidSolid, // 2-24
    ObjectKind::Other, // 2-25
    ObjectKind::Interactive, // 2-26
    ObjectKind::Interactive, // 2-27
];

pub const BANK2: [ObjectKind; BANK2_LEN as usize] = [
    ObjectKind::None, // 2-0
    ObjectKind::Other, // 2-1
    ObjectKind::Harmful, // 2-2
    ObjectKind::Other, // 2-3
    ObjectKind::Other, // 2-4
    ObjectKind::Harmful, // 2-5
    ObjectKind::Harmful, // 2-6
    ObjectKind::Other, // 2-7
    ObjectKind::Other, // 2-8
    ObjectKind::Harmful, // 2-9
    ObjectKind::Harmful, // 2-10
    ObjectKind::Harmful, // 2-11
    ObjectKind::Harmful, // 2-12
    ObjectKind::Other, // 2-13
    ObjectKind::Harmful, // 2-14
    ObjectKind::Harmful, // 2-15
    ObjectKind::Other, // 2-16
    ObjectKind::Other, // 2-17
    ObjectKind::Harmful, // 2-18
    ObjectKind::Harmful, // 2-19
    ObjectKind::Harmful, // 2-20
    ObjectKind::Harmful, // 2-21
    ObjectKind::Harmful, // 2-22
    ObjectKind::Other, // 2-23
    ObjectKind::Harmful, // 2-24
    ObjectKind::Other, // 2-25
    ObjectKind::Other, // 2-26
    ObjectKind::Other, // 2-27
    ObjectKind::Other, // 2-28
    ObjectKind::Other, // 2-29
    ObjectKind::Other, // 2-30
    ObjectKind::Other, // 2-31
    ObjectKind::Harmful, // 2-32
];

pub const BANK3: [ObjectKind; BANK3_LEN as usize] = [
    ObjectKind::None, // 3-0
    ObjectKind::Other, // 3-1
    ObjectKind::Harmful, // 3-2
    ObjectKind::Other, // 3-3
    ObjectKind::Harmful, // 3-4
    ObjectKind::Other, // 3-5
    ObjectKind::Harmful, // 3-6
    ObjectKind::Other, // 3-7
    ObjectKind::Harmful, // 3-8
    ObjectKind::Other, // 3-9
    ObjectKind::Other, // 3-10
    ObjectKind::Other, // 3-11
    ObjectKind::Other, // 3-12
    ObjectKind::Other, // 3-13
    ObjectKind::Other, // 3-14
    ObjectKind::Other, // 3-15
    ObjectKind::Other, // 3-16
    ObjectKind::Other, // 3-17
    ObjectKind::Other, // 3-18
    ObjectKind::Other, // 3-19
    ObjectKind::Other, // 3-20
    ObjectKind::Other, // 3-21
    ObjectKind::Harmful, // 3-22
    ObjectKind::Other, // 3-23
    ObjectKind::Other, // 3-24
    ObjectKind::Other, // 3-25
    ObjectKind::Other, // 3-26
    ObjectKind::Other, // 3-27
    ObjectKind::Other, // 3-28
    ObjectKind::Other, // 3-29
    ObjectKind::Other, // 3-30
    ObjectKind::Other, // 3-31
    ObjectKind::Other, // 3-32
    ObjectKind::Other, // 3-33
    ObjectKind::Other, // 3-34
    ObjectKind::Other, // 3-35
    ObjectKind::Other, // 3-36
    ObjectKind::Other, // 3-37
    ObjectKind::Other, // 3-38
    ObjectKind::Other, // 3-39
    ObjectKind::Other, // 3-40
    ObjectKind::Other, // 3-41
    ObjectKind::Other, // 3-42
    ObjectKind::Other, // 3-43
    ObjectKind::Other, // 3-44
];

pub const BANK11: [ObjectKind; BANK11_LEN as usize] = [
    ObjectKind::None, // 11-0
    ObjectKind::Other, // 11-1
    ObjectKind::Harmful, // 11-2
    ObjectKind::Other, // 11-3
    ObjectKind::Harmful, // 11-4
    ObjectKind::Harmful, // 11-5
    ObjectKind::Harmful, // 11-6
    ObjectKind::Other, // 11-7
    ObjectKind::Other, // 11-8
    ObjectKind::Harmful, // 11-9
    ObjectKind::Other, // 11-10
    ObjectKind::Other, // 11-11
];

pub const BANK12: [ObjectKind; BANK12_LEN as usize] = [
    ObjectKind::None, // 12-0
    ObjectKind::Other, // 12-1
    ObjectKind::Other, // 12-2
    ObjectKind::Other, // 12-3
    ObjectKind::Other, // 12-4
    ObjectKind::Solid, // 12-5
    ObjectKind::Harmful, // 12-6
    ObjectKind::Other, // 12-7
    ObjectKind::Other, // 12-8
    ObjectKind::Harmful, // 12-9
    ObjectKind::Harmful, // 12-10
    ObjectKind::Other, // 12-11
    ObjectKind::Harmful, // 12-12
    ObjectKind::Harmful, // 12-13
    ObjectKind::Harmful, // 12-14
    ObjectKind::Harmful, // 12-15
    ObjectKind::Other, // 12-16
    ObjectKind::Other, // 12-17
    ObjectKind::Other, // 12-18
    ObjectKind::Other, // 12-19
    ObjectKind::Other, // 12-20
    ObjectKind::Other, // 12-21
];

pub const BANK14: [ObjectKind; BANK14_LEN as usize] = [
    ObjectKind::None, // 14-0
    ObjectKind::Harmful, // 14-1
    ObjectKind::Other, // 14-2
    ObjectKind::Other, // 14-3
    ObjectKind::Other, // 14-4
    ObjectKind::Other, // 14-5
    ObjectKind::Other, // 14-6
    ObjectKind::Other, // 14-7
    ObjectKind::Other, // 14-8
    ObjectKind::Harmful, // 14-9
    ObjectKind::Other, // 14-10
    ObjectKind::Other, // 14-11
    ObjectKind::Other, // 14-12
    ObjectKind::Harmful, // 14-13
    ObjectKind::Harmful, // 14-14
    ObjectKind::Other, // 14-15
    ObjectKind::Harmful, // 14-16
    ObjectKind::Harmful, // 14-17
    ObjectKind::Harmful, // 14-18
    ObjectKind::Harmful, // 14-19
    ObjectKind::Other, // 14-20
    ObjectKind::Harmful, // 14-21
    ObjectKind::Harmful, // 14-22
    ObjectKind::Harmful, // 14-23
    ObjectKind::Harmful, // 14-24
];

pub const BANK15: [ObjectKind; BANK15_LEN as usize] = [
    ObjectKind::None, // 15-0
    ObjectKind::Solid, // 15-1
    ObjectKind::Solid, // 15-2
    ObjectKind::Solid, // 15-3
    ObjectKind::Solid, // 15-4
    ObjectKind::Interactive, // 15-5
    ObjectKind::Solid, // 15-6
    ObjectKind::Other, // 15-7
    ObjectKind::Other, // 15-8
    ObjectKind::Other, // 15-9
    ObjectKind::Other, // 15-10
    ObjectKind::Other, // 15-11
    ObjectKind::Solid, // 15-12
    ObjectKind::Interactive, // 15-13
    ObjectKind::Interactive, // 15-14
    ObjectKind::Interactive, // 15-15
    ObjectKind::Interactive, // 15-16
    ObjectKind::Interactive, // 15-17
    ObjectKind::Interactive, // 15-18
    ObjectKind::Interactive, // 15-19
    ObjectKind::Interactive, // 15-20
    ObjectKind::Interactive, // 15-21
    ObjectKind::Interactive, // 15-22
    ObjectKind::Solid, // 15-23
    ObjectKind::Solid, // 15-24
    ObjectKind::Other, // 15-25
    ObjectKind::Interactive, // 15-26
    ObjectKind::Solid, // 15-27
    ObjectKind::Solid, // 15-28
    ObjectKind::Solid, // 15-29
    ObjectKind::Solid, // 15-30
    ObjectKind::Solid, // 15-31
    ObjectKind::Solid, // 15-32
    ObjectKind::Solid, // 15-33
    ObjectKind::Solid, // 15-34
    ObjectKind::Solid, // 15-35
    ObjectKind::Solid, // 15-36
    ObjectKind::Solid, // 15-37
    ObjectKind::Solid, // 15-38
];

pub const BANK16: [ObjectKind; BANK16_LEN as usize] = [
    ObjectKind::None, // 16-0
    ObjectKind::Interactive, // 16-1
    ObjectKind::Harmful, // 16-2
    ObjectKind::Harmful, // 16-3
    ObjectKind::Harmful, // 16-4
    ObjectKind::Harmful, // 16-5
    ObjectKind::Harmful, // 16-6
    ObjectKind::Harmful, // 16-7
    ObjectKind::Harmful, // 16-8
    ObjectKind::Harmful, // 16-9
    ObjectKind::Harmful, // 16-10
    ObjectKind::Harmful, // 16-11
    ObjectKind::Harmful, // 16-12
    ObjectKind::Solid, // 16-13
    ObjectKind::Solid, // 16-14
    ObjectKind::Solid, // 16-15
    ObjectKind::Solid, // 16-16
    ObjectKind::Other, // 16-17
    ObjectKind::Other, // 16-18
    ObjectKind::Solid, // 16-19
    ObjectKind::Solid, // 16-20
    ObjectKind::Solid, // 16-21
    ObjectKind::Solid, // 16-22
    ObjectKind::Solid, // 16-23
    ObjectKind::Solid, // 16-24
    ObjectKind::Solid, // 16-25
    ObjectKind::Solid, // 16-26
    ObjectKind::Solid, // 16-27
    ObjectKind::Solid, // 16-28
    ObjectKind::Solid, // 16-29
    ObjectKind::Solid, // 16-30
];

pub const BANK17: [ObjectKind; BANK17_LEN as usize] = [
    ObjectKind::None, // 17-0
    ObjectKind::Harmful, // 17-1
    ObjectKind::Harmful, // 17-2
    ObjectKind::Harmful, // 17-3
    ObjectKind::Harmful, // 17-4
    ObjectKind::Harmful, // 17-5
    ObjectKind::Other, // 17-6
    ObjectKind::Harmful, // 17-7
    ObjectKind::Harmful, // 17-8
    ObjectKind::Harmful, // 17-9
    ObjectKind::Harmful, // 17-10
    ObjectKind::Harmful, // 17-11
    ObjectKind::Harmful, // 17-12
];

pub const BANK18: [ObjectKind; BANK18_LEN as usize] = [
    ObjectKind::None, // 18-0
    ObjectKind::Other, // 18-1
    ObjectKind::Other, // 18-2
    ObjectKind::Other, // 18-3
    ObjectKind::Other, // 18-4
    ObjectKind::Other, // 18-5
    ObjectKind::Harmful, // 18-6
];

pub static UNSUPPORTED_OCOS: LazyLock<HashSet<Tile>> = LazyLock::new(|| {
    HashSet::from([
        Tile(0, 1),
        Tile(0, 2),
        Tile(0, 11),
        Tile(0, 12),
        Tile(0, 13),
        Tile(0, 14),
        Tile(0, 15),
        Tile(0, 16),
        Tile(0, 17),
        Tile(0, 18),
        Tile(0, 19),
        Tile(0, 20),
        Tile(0, 25),
        Tile(0, 26),
        Tile(0, 27),
        Tile(0, 28),
        Tile(0, 29),
        Tile(0, 30),
        Tile(0, 31),
        Tile(0, 32),
        Tile(0, 33),
        Tile(0, 34),
        Tile(0, 36),
        Tile(0, 37),
        Tile(0, 38),
        Tile(0, 39),
        Tile(0, 40),
        Tile(0, 41),
        Tile(0, 42),
        Tile(0, 43),
        Tile(0, 44),
        Tile(0, 45),
        Tile(0, 46),
        Tile(0, 47),
        Tile(0, 48),
        Tile(0, 49),
        Tile(0, 247),
        Tile(0, 248),
        Tile(0, 249),
        Tile(0, 250),
        Tile(0, 251),
        Tile(0, 252),
        Tile(0, 253),
        Tile(0, 254),
        Tile(0, 255),
        Tile(1, 7),
        Tile(1, 8),
        Tile(1, 9),
        Tile(1, 11),
        Tile(1, 17),
        Tile(1, 18),
        Tile(1, 21),
        Tile(1, 24),
        Tile(1, 25),
        Tile(1, 26),
        Tile(1, 27),
        Tile(2, 8),
        Tile(2, 13),
        Tile(2, 18),
        Tile(2, 19),
        Tile(2, 23),
        Tile(3, 29),
        Tile(5, 1),
        Tile(5, 2),
        Tile(5, 3),
        Tile(7, 17),
        Tile(8, 1),
        Tile(8, 2),
        Tile(8, 3),
        Tile(8, 4),
        Tile(8, 5),
        Tile(8, 12),
        Tile(8, 15),
        Tile(8, 16),
        Tile(8, 17),
        Tile(12, 1),
        Tile(12, 2),
        Tile(12, 3),
        Tile(12, 4),
        Tile(12, 5),
        Tile(12, 6),
        Tile(12, 7),
        Tile(12, 8),
        Tile(12, 9),
        Tile(12, 10),
        Tile(12, 11),
        Tile(12, 12),
        Tile(12, 13),
        Tile(12, 14),
        Tile(12, 15),
        Tile(12, 16),
        Tile(12, 17),
        Tile(12, 18),
        Tile(12, 19),
        Tile(12, 20),
        Tile(12, 21),
        Tile(15, 1),
        Tile(15, 2),
        Tile(15, 3),
        Tile(15, 4),
        Tile(15, 6),
        Tile(15, 7),
        Tile(15, 8),
        Tile(15, 9),
        Tile(15, 10),
        Tile(15, 11),
        Tile(15, 13),
        Tile(15, 14),
        Tile(15, 15),
        Tile(15, 16),
        Tile(15, 17),
        Tile(15, 18),
        Tile(15, 19),
        Tile(15, 20),
        Tile(15, 21),
        Tile(15, 25),
        Tile(15, 26),
        Tile(16, 1),
        Tile(16, 2),
        Tile(16, 3),
        Tile(16, 4),
        Tile(16, 5),
        Tile(16, 6),
        Tile(16, 7),
        Tile(16, 8),
        Tile(16, 9),
        Tile(16, 10),
        Tile(16, 11),
        Tile(16, 12),
        Tile(16, 13),
        Tile(16, 14),
        Tile(16, 15),
        Tile(16, 16),
        Tile(16, 17),
        Tile(16, 18),
        Tile(16, 19),
        Tile(16, 20),
        Tile(16, 21),
        Tile(16, 22),
        Tile(16, 23),
        Tile(16, 24),
        Tile(16, 25),
        Tile(16, 26),
        Tile(16, 27),
        Tile(16, 28),
        Tile(16, 29),
        Tile(16, 30),
        Tile(19, 51),
        Tile(19, 52),
        Tile(19, 53),
        Tile(19, 54),
        Tile(19, 55),
        Tile(19, 56),
        Tile(19, 57),
        Tile(19, 58),
        Tile(19, 59),
        Tile(19, 60),
        Tile(19, 61),
        Tile(19, 62),
        Tile(19, 63),
        Tile(19, 64),
        Tile(19, 65),
        Tile(19, 66),
        Tile(19, 67),
        Tile(19, 68),
        Tile(19, 69),
        Tile(19, 70),
        Tile(19, 71),
        Tile(19, 72),
        Tile(19, 73),
        Tile(19, 74),
        Tile(19, 75),
        Tile(19, 76),
        Tile(19, 77),
        Tile(19, 78),
        Tile(19, 79),
        Tile(19, 80),
        Tile(19, 81),
        Tile(19, 82),
        Tile(19, 83),
        Tile(19, 84),
        Tile(19, 85),
        Tile(19, 86),
        Tile(19, 87),
        Tile(19, 88),
        Tile(19, 89),
        Tile(19, 90),
        Tile(19, 91),
        Tile(19, 92),
        Tile(19, 93),
        Tile(19, 94),
        Tile(19, 95),
        Tile(19, 96),
        Tile(19, 97),
        Tile(19, 98),
        Tile(19, 99),
        Tile(19, 100),
        Tile(19, 101),
        Tile(19, 102),
        Tile(19, 103),
        Tile(19, 104),
        Tile(19, 105),
        Tile(19, 106),
        Tile(19, 107),
        Tile(19, 108),
        Tile(19, 109),
        Tile(19, 110),
        Tile(19, 111),
        Tile(19, 112),
        Tile(19, 113),
        Tile(19, 114),
        Tile(19, 115),
        Tile(19, 116),
        Tile(19, 117),
        Tile(19, 118),
        Tile(19, 119),
        Tile(19, 120),
        Tile(19, 121),
        Tile(19, 122),
        Tile(19, 123),
        Tile(19, 124),
        Tile(19, 125),
        Tile(19, 126),
        Tile(19, 127),
        Tile(19, 128),
        Tile(19, 129),
        Tile(19, 130),
        Tile(19, 131),
        Tile(19, 132),
        Tile(19, 133),
        Tile(19, 134),
        Tile(19, 135),
        Tile(19, 136),
        Tile(19, 137),
        Tile(19, 138),
        Tile(19, 139),
        Tile(19, 140),
        Tile(19, 141),
        Tile(19, 142),
        Tile(19, 143),
        Tile(19, 144),
        Tile(19, 145),
        Tile(19, 146),
        Tile(19, 147),
        Tile(19, 148),
        Tile(19, 149),
        Tile(19, 150),
    ])
});
