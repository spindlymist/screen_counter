use crate::metrics::Metric;

pub const TOOLTIP_SYMBOL: char = 'ⓘ';
pub const TOOLTIP_UNIQUE: &'static str = "\
    The number of screens that are not exact copies of other screens.\n\
    \n\
    Two screens are considered distinct if they differ by at least one tile, or differ in the tilesets or other \
    assets used.";
pub const TOOLTIP_DUPLICATES: &'static str = "\
    The number of screens that are exact copies of other screens.\n\
    \n\
    Two screens are considered distinct if they differ by at least one tile, or differ in the tilesets or other \
    assets used.";
pub const TOOLTIP_EXCLUDE_DUPLICATES: &'static str = "\
    When enabled, screens that are exact copies of other screens are not counted.\n\
    \n\
    Two screens are considered distinct if they differ by at least one tile, or differ in the tilesets or other \
    assets used.";
pub const TOOLTIP_IGNORE_LIQUIDS: &'static str = "\
    When enabled, objects from the Liquids bank are ignored when determining interactivity and collision.\n\
    \n\
    This is useful because screens that have no interaction/collision besides liquids are usually just buffers to \
    keep the player from jumping or gliding out of bounds.";
pub const TOOLTIP_LOCK_SORT: &'static str = "\
    When enabled, the list order will not change after toggling options.";

impl Metric {
    pub fn tooltip(&self) -> Option<&'static str> {
        match self {
            Metric::Interactive => Some("\
                Screens that have collision, hazards (like enemies or spikes), or other interactive objects (like shifts, \
                powerups, or updrafts).\n\
                \n\
                If Ignore liquids is enabled, hazardous objects from the Liquids bank are not considered interactive."
            ),
            Metric::Noninteractive => Some("\
                Screens that lack collision, hazards (like enemies and spikes), and other interactive objects (like shifts, \
                powerups, and updrafts). Typically sky or ocean screens.\n\
                \n\
                If Ignore liquids is enabled, hazardous objects from the Liquids bank are considered noninteractive."
            ),
            Metric::Collision => Some("\
                Screens that have tiles on layer 3 or solid objects. Most solid objects are found in banks 15 and 16.\n\
                \n\
                If Ignore liquids is enabled, solid objects from the Liquids bank are not considered to have collision."
            ),
            Metric::Collisionless => Some("\
                Screens that have no tiles on layer 3 and no solid objects. Most solid objects are found in banks 15 and 16.\n\
                \n\
                If Ignore liquids is enabled, solid objects from the Liquids bank are considered collisionless."
            ),
            _ => None,
        }
    }
}
