//! The launcher's icons: a duotone family of its own, and the platform and store marks
//! the GPUI app already ships.

use rune::Icon;

macro_rules! own {
    ($($name:ident = $file:literal),* $(,)?) => {
        $(pub static $name: Icon = Icon::svg($file, include_str!(concat!("../icons/", $file, ".svg")));)*
    };
}

macro_rules! shipped {
    ($($name:ident = $file:literal),* $(,)?) => {
        $(pub static $name: Icon = Icon::svg(
            $file,
            include_str!(concat!("../../crates/lapis-launcher-app/assets/icons/", $file, ".svg")),
        );)*
    };
}

own!(
    BACK = "back",
    CLOUD = "cloud",
    CALENDAR = "calendar",
    CHECK = "check",
    CLOCK = "clock",
    CONTROLLER = "controller",
    DOWNLOAD = "download",
    DRIVE = "drive",
    EXPAND = "expand",
    FILM = "film",
    FORWARD = "forward",
    GRID = "grid",
    HOME = "home",
    INFO = "info",
    LIBRARY = "library",
    MUTE = "mute",
    PAUSE = "pause",
    SEARCH = "search",
    SORT = "sort",
    SOUND = "sound",
    STAR = "star",
    PLAY = "play",
);

shipped!(
    WINDOWS = "os-windows",
    LINUX = "os-linux",
    APPLE = "os-apple",
    STEAM = "brand-steam",
    STEAM_DECK = "brand-steamdeck",
    GOOGLE_DRIVE = "brand-google",
);
