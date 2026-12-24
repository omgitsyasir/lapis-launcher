//! Discord's state in plain words: what works, what does not, and what to do about it.

use lapis_launcher_core::DiscordStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Good,
    Calm,
    Attention,
    Bad,
}

/// The step that would help, when the launcher can take it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fix {
    TurnOnExtension,
    OpenExtensions,
    ApplicationId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Health {
    pub tone: Tone,
    pub title: &'static str,
    pub detail: String,
    pub fix: Option<Fix>,
}

fn health(tone: Tone, title: &'static str, detail: &str, fix: Option<Fix>) -> Health {
    Health {
        tone,
        title,
        detail: detail.to_owned(),
        fix,
    }
}

const SOCIAL_SDK: &str = "With an application of your own, open it in Discord's developer portal and turn on “Discord Social SDK” (Getting Started, then Submit): until then Discord accepts the ID and stays silent. Otherwise restart Discord.";

/// `enabled` is whether the extension is switched on, when it is known.
pub fn judge(status: &DiscordStatus, enabled: Option<bool>) -> Health {
    match status.extension.as_str() {
        "notInstalled" => {
            return health(
                Tone::Bad,
                "The Discord extension is not installed",
                "Install “lapis-discord” on the Extensions page.",
                Some(Fix::OpenExtensions),
            );
        }
        "notRunning" if enabled == Some(false) => {
            return health(
                Tone::Attention,
                "The Discord extension is switched off",
                "Your settings are kept. Switch it on to show anything on Discord.",
                Some(Fix::TurnOnExtension),
            );
        }
        "notRunning" => {
            return health(
                Tone::Bad,
                "The Discord extension is not running",
                "Check it on the Extensions page, or restart Lapis.",
                Some(Fix::OpenExtensions),
            );
        }
        _ => {}
    }
    if !status.application_id_configured {
        return health(
            Tone::Attention,
            "Discord needs an application ID",
            "This build of Lapis has none of its own. Enter yours below.",
            Some(Fix::ApplicationId),
        );
    }
    if let Some(problem) = &status.problem {
        return explain(&problem.code, &problem.message);
    }
    if status.showing {
        return health(
            Tone::Good,
            "Showing on your profile",
            "Friends can see your card now.",
            None,
        );
    }
    if status.discord == "connected" {
        return health(
            Tone::Good,
            "Connected",
            "Nothing is showing at the moment: no game runs, or your settings hide it.",
            None,
        );
    }
    if !status.detected {
        return not_open();
    }
    health(
        Tone::Calm,
        "Waiting for Discord",
        &format!("Discord is open but has not answered yet. Lapis keeps trying. {SOCIAL_SDK}"),
        None,
    )
}

fn not_open() -> Health {
    health(
        Tone::Calm,
        "Discord is not open",
        "Open the Discord desktop app on this computer. Lapis connects by itself; the website alone is not enough.",
        None,
    )
}

fn explain(code: &str, message: &str) -> Health {
    match code {
        "discord.not-running" => not_open(),
        "discord.handshake" => health(
            Tone::Attention,
            "Discord did not accept the connection",
            SOCIAL_SDK,
            None,
        ),
        "discord.closed" | "discord.io" => health(
            Tone::Calm,
            "The connection to Discord dropped",
            "Lapis reconnects by itself. If it does not within a minute, restart Discord.",
            None,
        ),
        "discord.application-id-missing" => health(
            Tone::Attention,
            "Discord needs an application ID",
            "Enter one below, 17 to 20 digits.",
            Some(Fix::ApplicationId),
        ),
        "discord.invalid-setting" => health(
            Tone::Attention,
            "The application ID is not valid",
            "It must be 17 to 20 digits. Correct it below, or clear it to use the one Lapis comes with.",
            Some(Fix::ApplicationId),
        ),
        "discord.library-missing" => health(
            Tone::Bad,
            "The extension may not read your library",
            "Allow “library” for lapis-discord on the Extensions page.",
            Some(Fix::OpenExtensions),
        ),
        "discord.rejected" => health(
            Tone::Attention,
            "Discord refused the card",
            &format!("It said: {message}. Try a ready-made look below, or shorter texts."),
            None,
        ),
        "discord.protocol" => health(
            Tone::Bad,
            "Discord sent an answer Lapis does not understand",
            "Update Discord and the lapis-discord extension, then restart both.",
            None,
        ),
        _ => health(Tone::Attention, "Discord reported a problem", message, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lapis_launcher_core::DiscordProblem;

    fn status() -> DiscordStatus {
        DiscordStatus {
            detected: true,
            discord: "connected".into(),
            showing: true,
            problem: None,
            extension: "running".into(),
            application_id_configured: true,
        }
    }

    #[test]
    fn a_working_card_is_good_and_a_missing_piece_names_its_fix() {
        let mut now = status();
        assert_eq!(judge(&now, Some(true)).tone, Tone::Good);
        now.application_id_configured = false;
        assert_eq!(judge(&now, None).fix, Some(Fix::ApplicationId));
        now.extension = "notRunning".into();
        assert_eq!(judge(&now, Some(false)).fix, Some(Fix::TurnOnExtension));
        assert_eq!(judge(&now, Some(true)).fix, Some(Fix::OpenExtensions));
        now.extension = "notInstalled".into();
        assert_eq!(judge(&now, None).fix, Some(Fix::OpenExtensions));
    }

    #[test]
    fn every_problem_the_extension_reports_has_words_of_its_own() {
        for code in [
            "discord.not-running",
            "discord.handshake",
            "discord.protocol",
            "discord.closed",
            "discord.rejected",
            "discord.invalid-setting",
            "discord.application-id-missing",
            "discord.io",
            "discord.library-missing",
        ] {
            assert_ne!(explain(code, "x").title, "Discord reported a problem");
        }
        let mut now = status();
        now.problem = Some(DiscordProblem {
            code: "discord.new".into(),
            message: "Something new".into(),
        });
        assert_eq!(judge(&now, None).detail, "Something new");
    }

    #[test]
    fn a_closed_discord_is_told_from_a_silent_one() {
        let mut now = status();
        (now.showing, now.discord) = (false, "disconnected".into());
        assert_eq!(judge(&now, None).title, "Waiting for Discord");
        now.detected = false;
        assert_eq!(judge(&now, None).title, "Discord is not open");
    }
}
