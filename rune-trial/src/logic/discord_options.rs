//! Every Rich Presence option once: its key, its words, and how it is chosen. The settings
//! page and a game's Discord tab are both drawn from this list, so neither can lack one.

use super::discord_config::{MAX_FLASH_SECONDS, MAX_IDLE_MINUTES};

/// What a line shows. `custom` opens a template.
pub const LINES: &[(&str, &str)] = &[
    ("status", "What you are doing"),
    ("title", "Title"),
    ("achievements", "Achievements"),
    ("playtime", "Playtime"),
    ("custom", "My own text"),
    ("none", "Nothing"),
];

pub const PRIVACY: &[(&str, &str)] = &[
    ("full", "Everything"),
    ("gameOnly", "Game only"),
    ("generic", "Unnamed game"),
    ("off", "Nothing"),
];

/// The tokens a text may use, and what each stands for.
pub const TOKENS: &[(&str, &str)] = &[
    ("{title}", "the game's title"),
    ("{status}", "what the game says you are doing"),
    ("{achievements}", "unlocked and total, like 24/63"),
    ("{playtime}", "all your time in it, like 38 h"),
    ("{session}", "time since you started, like 1 h 05 min"),
    ("{platform}", "where the game is from, like Steam"),
    ("{device}", "this computer's name"),
    (
        "{field:key}",
        "one value the game reports; put its name after the colon",
    ),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// When anything shows, and how much.
    Who,
    Words,
    /// What the game itself reports through Steam.
    Reported,
    Pictures,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reach {
    Both,
    /// Only for every game at once.
    Everywhere,
    /// Only for one game.
    Game,
}

#[derive(Clone, Copy)]
pub enum Kind {
    Switch,
    Pick(&'static [(&'static str, &'static str)]),
    /// A whole number, or `null` for never.
    Count {
        max: u32,
        unit: &'static str,
        off: &'static str,
        picks: &'static [u32],
    },
    Line,
    Text,
    /// Names separated by commas.
    Names,
    AppId,
}

pub struct Opt {
    pub key: &'static str,
    pub title: &'static str,
    pub note: &'static str,
    pub kind: Kind,
    pub part: Part,
    pub reach: Reach,
}

const fn opt(
    part: Part,
    key: &'static str,
    title: &'static str,
    note: &'static str,
    kind: Kind,
) -> Opt {
    Opt {
        key,
        title,
        note,
        kind,
        part,
        reach: Reach::Both,
    }
}

const fn only(reach: Reach, mut opt: Opt) -> Opt {
    opt.reach = reach;
    opt
}

#[rustfmt::skip]
pub const OPTIONS: &[Opt] = &[
    opt(Part::Who, "enabled", "Show what you play on Discord", "Friends see the game on your profile while it runs.", Kind::Switch),
    opt(Part::Who, "privacy", "How much friends see", "“Game only” leaves out your status, playtime, achievements, party and links. “Unnamed game” only says that you are playing.", Kind::Pick(PRIVACY)),
    only(Reach::Everywhere, opt(Part::Who, "browsing", "Show when you are only browsing", "“Browsing library” while the Lapis window is on screen and no game runs.", Kind::Switch)),
    opt(Part::Who, "hideAdult", "Hide adult games", "Shows nothing for games tagged NSFW or Adult.", Kind::Switch),
    opt(Part::Who, "hideUnfocused", "Hide while another window is in front", "Works for games Lapis starts itself. A game that a store app starts stays shown.", Kind::Switch),
    opt(Part::Who, "idleHideMinutes", "Hide when you step away", "After this long without a key press or mouse movement.", Kind::Count { max: MAX_IDLE_MINUTES, unit: "min", off: "Never", picks: &[5, 15, 30, 60, 120] }),
    only(Reach::Game, opt(Part::Who, "applicationId", "Discord application for this game", "Its ID, 17 to 20 digits. Discord then shows that application's name and its uploaded images. Leave empty to use the general one.", Kind::AppId)),

    opt(Part::Words, "name", "Heading", "What follows “Playing” on the card.", Kind::Pick(&[("game", "The game's name"), ("lapis", "Lapis")])),
    opt(Part::Words, "memberList", "In the member list", "The short line under your name in servers.", Kind::Pick(&[("name", "The game's name"), ("line1", "First line"), ("line2", "Second line"), ("appName", "Lapis")])),
    opt(Part::Words, "line1", "First line", "", Kind::Line),
    opt(Part::Words, "line2", "Second line", "", Kind::Line),
    opt(Part::Words, "timer", "Timer", "", Kind::Pick(&[("session", "Time this session"), ("total", "Total playtime"), ("none", "No timer")])),
    opt(Part::Words, "party", "Party size", "Shown when the game reports one, like “1 of 4”.", Kind::Switch),
    opt(Part::Words, "achievementFlashSeconds", "Announce achievements", "An unlocked achievement takes the second line for this long.", Kind::Count { max: MAX_FLASH_SECONDS, unit: "s", off: "Off", picks: &[5, 10, 30] }),

    opt(Part::Reported, "steamFields", "Use what the game reports", "Many Steam games say what you are doing, like “Exploring Greenpath”.", Kind::Pick(&[("status", "Its status"), ("keys", "Status and chosen values"), ("none", "Nothing")])),
    opt(Part::Reported, "steamKeys", "Values your texts may use", "Their names, separated by commas. Use each as {field:name} in your own text.", Kind::Names),
    opt(Part::Reported, "unresolved", "When a status cannot be read", "Some games report a code that Lapis has no words for.", Kind::Pick(&[("fallback", "Show my text"), ("hide", "Leave it out"), ("raw", "Show the code")])),
    opt(Part::Reported, "fallbackText", "Text to show instead", "", Kind::Text),

    opt(Part::Pictures, "largeImage", "Large picture", "Needs artwork from the web: Discord cannot show files from this computer. Without any, the Lapis logo shows.", Kind::Pick(&[("cover", "Cover"), ("hero", "Banner"), ("icon", "Icon"), ("logo", "Logo")])),
    opt(Part::Pictures, "largeImageText", "Its hover text", "Shown when someone points at the large picture.", Kind::Text),
    opt(Part::Pictures, "smallImage", "Badge in its corner", "", Kind::Pick(&[("lapis", "Lapis logo"), ("platform", "Platform"), ("device", "This device"), ("none", "None")])),
    opt(Part::Pictures, "smallImageText", "The badge's hover text", "Used with the Lapis logo. The other badges name themselves.", Kind::Text),
    opt(Part::Pictures, "clickable", "Opens the store page", "Clicking this part of the card opens the game's store page.", Kind::Pick(&[("off", "Nothing"), ("title", "First line"), ("line2", "Second line"), ("art", "Large picture")])),
];
