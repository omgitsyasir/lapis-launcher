//! Parts of the pages a headless render picks with `LAPIS_TRIAL_TAB`.

use super::{add, ext, queue, search};
use crate::state::State;

pub fn pose(s: &mut State) {
    let tab = std::env::var("LAPIS_TRIAL_TAB").unwrap_or_default();
    match tab.as_str() {
        "folder" => add::by_folder(s),
        // The working folder, which nothing here changes.
        "probe" => {
            if let Ok(folder) = std::env::current_dir() {
                add::by_folder(s);
                add::look(s, folder);
            }
        }
        "candidate" => {
            if let Some(found) = s.areas.get.search.results.last().cloned() {
                search::look(s, found);
            }
        }
        "details" => {
            if let Some(job) = s.areas.get.queue.jobs.first().map(|j| j.id) {
                queue::show(s, job);
            }
        }
        other => ext::pose(s, other),
    }
}
