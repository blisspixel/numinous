use crate::Era;

/// Playback speeds measured by the regional report, in baseline column order.
pub const REGIONAL_FLASH_SPEEDS: [usize; 4] = [1, 2, 4, 8];

/// Regional window-mean observations above three flashes per second on
/// automatic catalog tours at seed zero. Each row gives the room, Era, then
/// general and red peak rates at 1x, 2x, 4x and 8x. Zero means within budget.
/// The nightly report retains rates below the limit and their window origins.
pub const KNOWN_OVER_FLASH_AREA: &[(&str, Era, [u8; 4], [u8; 4])] = &[
    ("aizawa", Era::EightBit, [0, 0, 4, 6], [0, 0, 0, 0]),
    ("aizawa", Era::Vector, [7, 5, 6, 6], [0, 0, 0, 0]),
    ("aizawa", Era::Modern, [7, 5, 6, 6], [0, 0, 0, 0]),
    ("duffing", Era::Phosphor, [0, 0, 0, 5], [0, 0, 0, 0]),
    ("duffing", Era::EightBit, [0, 0, 0, 5], [0, 0, 0, 0]),
    ("duffing", Era::Vector, [5, 5, 7, 11], [0, 0, 0, 0]),
    ("duffing", Era::Modern, [5, 4, 6, 11], [0, 0, 0, 0]),
    ("gingerbread", Era::EightBit, [5, 4, 4, 8], [0, 0, 0, 0]),
    ("gingerbread", Era::Vector, [5, 4, 4, 8], [0, 0, 0, 0]),
    ("gingerbread", Era::Modern, [4, 4, 4, 8], [0, 0, 0, 0]),
    ("gumowski-mira", Era::EightBit, [0, 0, 5, 6], [0, 0, 0, 0]),
    ("gumowski-mira", Era::Vector, [5, 8, 10, 13], [0, 0, 0, 0]),
    ("gumowski-mira", Era::Modern, [5, 8, 9, 12], [0, 0, 0, 0]),
    ("henon-heiles", Era::EightBit, [0, 0, 0, 7], [0, 0, 0, 0]),
    ("henon-heiles", Era::Vector, [5, 4, 7, 11], [0, 0, 0, 0]),
    ("henon-heiles", Era::Modern, [4, 4, 7, 8], [0, 0, 0, 0]),
    ("hopalong", Era::Phosphor, [6, 4, 0, 6], [0, 0, 0, 0]),
    ("hopalong", Era::EightBit, [10, 7, 6, 8], [0, 0, 0, 0]),
    ("hopalong", Era::Vector, [13, 9, 9, 9], [0, 0, 0, 0]),
    ("hopalong", Era::Modern, [13, 9, 9, 9], [0, 0, 0, 0]),
    ("lorenz", Era::Phosphor, [6, 6, 7, 10], [0, 0, 0, 0]),
    ("lorenz", Era::EightBit, [14, 13, 12, 15], [0, 0, 0, 0]),
    ("lorenz", Era::Vector, [13, 15, 14, 15], [0, 0, 0, 0]),
    ("lorenz", Era::Modern, [13, 15, 14, 15], [0, 0, 0, 0]),
    ("sinai-billiard", Era::Phosphor, [0, 0, 4, 6], [0, 0, 0, 0]),
    ("sinai-billiard", Era::EightBit, [0, 0, 4, 6], [0, 0, 0, 0]),
    ("sinai-billiard", Era::Vector, [5, 8, 7, 13], [0, 0, 0, 0]),
    ("sinai-billiard", Era::Modern, [5, 6, 6, 13], [0, 0, 0, 0]),
    ("sprott", Era::Vector, [4, 6, 7, 9], [0, 0, 0, 0]),
    ("sprott", Era::Modern, [4, 5, 5, 9], [0, 0, 0, 0]),
    ("the-magnet", Era::Phosphor, [4, 0, 4, 6], [0, 0, 0, 0]),
    ("the-magnet", Era::EightBit, [0, 0, 4, 6], [0, 0, 0, 0]),
    ("the-magnet", Era::Vector, [10, 7, 9, 10], [0, 0, 0, 0]),
    ("the-magnet", Era::Modern, [8, 6, 9, 9], [0, 0, 0, 0]),
    ("thomas", Era::Phosphor, [0, 0, 4, 6], [0, 0, 0, 0]),
    ("thomas", Era::EightBit, [4, 0, 4, 6], [0, 0, 0, 0]),
    ("thomas", Era::Vector, [6, 6, 7, 6], [0, 0, 0, 0]),
    ("thomas", Era::Modern, [6, 6, 7, 6], [0, 0, 0, 0]),
    ("times-tables", Era::Vector, [0, 0, 0, 6], [0, 0, 0, 0]),
];
