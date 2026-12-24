//! The launcher's icons: a duotone family of its own, and the platform and store marks
//! the GPUI app already ships.

use rune::Icon;

macro_rules! own {
    ($($name:ident = $file:literal),* $(,)?) => {
        $(#[allow(dead_code)] pub static $name: Icon = Icon::svg($file, include_str!(concat!("../icons/", $file, ".svg")));)*
    };
}

macro_rules! shipped {
    ($($name:ident = $file:literal),* $(,)?) => {
        $(#[allow(dead_code)] pub static $name: Icon = Icon::svg(
            $file,
            include_str!(concat!("../../crates/lapis-launcher-app/assets/icons/", $file, ".svg")),
        );)*
    };
}

own!(
    ADD = "add",
    MINUS = "minus",
    EDIT = "edit",
    TRASH = "trash",
    MORE = "more",
    CLOSE = "close",
    BELL = "bell",
    REFRESH = "refresh",
    FILTER = "filter",
    PIN = "pin",
    COPY = "copy",
    USER = "user",
    SHIELD = "shield",
    WARNING = "warning",
    DOWN = "down",
    UP = "up",
    TERMINAL = "terminal",
    DEVICE = "device",
    KEY = "key",
    LINK = "link",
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
    STOP = "stop",
    SOUND = "sound",
    STAR = "star",
    PLAY = "play",
    DISCOVER = "discover",
    STATS = "stats",
    SETTINGS = "settings",
    EXTENSIONS = "extensions",
    NEWS = "news",
    CPU = "cpu",
    FOLDER = "folder",
    EXTERNAL = "external",
    SAVE = "save",
    HIDE = "hide",
    LIST = "list",
    BANNERS = "banners",
    SLIDERS = "sliders",
    ACTIVITY = "activity",
    PAINT = "paint",
);

shipped!(
    WINDOWS = "os-windows",
    LINUX = "os-linux",
    APPLE = "os-apple",
    STEAM = "brand-steam",
    STEAM_DECK = "brand-steamdeck",
    GOOGLE_DRIVE = "brand-google",
    DISCORD = "discord",
    S3 = "brand-s3",
    SERVER = "server-node",
    EMULATOR = "emulator-shield",
    LOCK = "lock",
    CLOUD_ALERT = "cloud-alert",
    CLOUD_SYNC = "cloud-sync",
    PACKAGE = "package",
    MOD = "mod-chip",
);
