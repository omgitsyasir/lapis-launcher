//! The processor tools every game can choose from.

use lapis_domain::{ProcessorSettings, ProcessorTool};
use lapis_engine::EngineError;
use lapis_launcher_core::{Backend, engine_error};
use rune::{El, col};

use super::shared::*;
use crate::icons;
use crate::logic::processor_presets::is_steamless_tool;
use crate::state::State;
use crate::views::controls::{button, note};

/// Changes the tools as the engine has them now. Nothing is written unless they could be
/// read, so a failed read can never empty the list.
async fn edit(
    backend: Backend,
    change: impl FnOnce(&mut ProcessorSettings) -> Result<(), String> + Send,
) -> Result<Vec<ProcessorTool>, EngineError> {
    let mut settings = backend.processor_settings().await?;
    change(&mut settings).map_err(|why| engine_error("processor.tools", why))?;
    backend.set_processor_settings(settings).await?;
    Ok(backend.processor_settings().await?.tools)
}

pub fn change(
    s: &mut State,
    done: (&'static str, &'static str),
    change: impl FnOnce(&mut ProcessorSettings) -> Result<(), String> + Send + 'static,
    then: impl FnOnce(&mut State) + Send + 'static,
) {
    act(
        s,
        "tools",
        "The tools were not changed",
        move |b| edit(b, change),
        move |s, tools| {
            s.areas.launch.tools = Loaded::Ready(tools);
            s.toast(done.0, done.1);
            then(s);
        },
    );
}

fn users(s: &State, tool: &str) -> usize {
    let games = s.entities.values();
    games
        .filter(|g| g.processor.enabled && g.processor.tool_id.as_deref() == Some(tool))
        .count()
}

fn remove(s: &mut State, tool: &ProcessorTool) {
    let id = tool.id.clone();
    let used = match users(s, &id) {
        0 => "No game uses it.".into(),
        n => format!(
            "{} will start with the original executable.",
            count(n, "game")
        ),
    };
    s.confirm(
        format!("Remove {}?", tool.name),
        format!("{used} The program itself stays on this PC."),
        "Remove",
        true,
        move |s| {
            change(
                s,
                ("Tool removed", "The program itself is still on this PC."),
                move |settings| {
                    settings.tools.retain(|t| t.id != id);
                    Ok(())
                },
                |_| {},
            );
        },
    );
}

/// Puts a newer download in place of the old one, also for the variants made from it.
fn renew(tools: &mut Vec<ProcessorTool>, tool: ProcessorTool) {
    let Some(at) = tools.iter().position(|t| t.id == tool.id) else {
        tools.push(tool);
        return;
    };
    let old = std::mem::replace(&mut tools[at], tool.clone());
    for variant in tools.iter_mut().filter(|t| t.path == old.path) {
        variant.path = tool.path.clone();
    }
}

fn ask_download(s: &mut State) {
    s.confirm(
        "Download Steamless?",
        "The command line version of Steamless by atom0s is downloaded from its releases on \
         GitHub into the Lapis folder and added as a tool. Use it only on games you own.",
        "Download",
        false,
        |s| {
            act(
                s,
                "steamless",
                "Steamless was not added",
                |b| async move {
                    let tool = b.download_steamless_tool().await?;
                    edit(b, move |settings| {
                        renew(&mut settings.tools, tool);
                        Ok(())
                    })
                    .await
                },
                |s, tools| {
                    s.areas.launch.tools = Loaded::Ready(tools);
                    s.toast("Steamless is ready", "Choose it in a game's Launch tab.");
                },
            );
        },
    );
}

pub fn card(s: &State) -> El {
    let have = s.areas.launch.tools.ready();
    let have = have.is_some_and(|t| t.iter().any(is_steamless_tool));
    let label = if have {
        "Update Steamless"
    } else {
        "Get Steamless"
    };
    let end = work_button(s, "steamless", &icons::DOWNLOAD, label, ask_download);
    let list = s.areas.launch.tools.view("Reading the tools…", |tools| {
        let mut list = col().w_full().gap(8.0);
        if tools.is_empty() {
            list = list.child(note(
                "No tool yet. Get Steamless above, or add a program of your own below.",
            ));
        }
        for tool in tools {
            let gone = tool.clone();
            let args = if tool.args.is_empty() {
                "no arguments"
            } else {
                &tool.args
            };
            let detail = format!(
                "{}\n{args}  →  {}  ·  at most {} s",
                tool.path, tool.output_pattern, tool.timeout_sec
            );
            let used = users(s, &tool.id);
            let mut badges = vec![badge(&tool.id, crate::theme::muted())];
            if used > 0 {
                let games = format!("Used by {}", count(used, "game"));
                badges.push(badge(&games, crate::theme::blue()));
            }
            let end = button(&format!("tool-gone-{}", tool.id), &icons::TRASH, "")
                .label(format!("Remove {}", tool.name))
                .on_press(move |s: &mut State| remove(s, &gone));
            let key = format!("tool-{}", tool.id);
            list = list.child(entry(key, heading(&tool.name, badges), detail, end));
        }
        list
    });
    super::shared::card(&icons::CPU, "Executable processors", end)
        .child(note(
            "Programs that change a copy of a game's executable before it starts. A game only \
             uses one when you choose it in the game's Launch tab.",
        ))
        .child(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(id: &str, path: &str) -> ProcessorTool {
        ProcessorTool {
            id: id.into(),
            path: path.into(),
            ..ProcessorTool::default()
        }
    }

    #[test]
    fn variants_follow_a_new_download() {
        let mut tools = vec![
            tool("steamless", "v1/cli.exe"),
            tool("steamless-realign", "v1/cli.exe"),
            tool("mine", "mine.exe"),
        ];
        renew(&mut tools, tool("steamless", "v2/cli.exe"));
        let paths: Vec<&str> = tools.iter().map(|t| t.path.as_str()).collect();
        assert_eq!(paths, ["v2/cli.exe", "v2/cli.exe", "mine.exe"]);
    }
}
