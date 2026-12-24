//! What forms and dialogs keep between frames.

use std::collections::{HashMap, HashSet};

use rune::{El, TextEdit};

use crate::state::State;

/// The text of every field, by key. Keys start with their area: `edit.title`.
#[derive(Default)]
pub struct Form {
    fields: HashMap<String, TextEdit>,
    /// Which list of choices is open.
    pub open: Option<String>,
    /// Sections folded out.
    pub unfolded: HashSet<String>,
}

impl Form {
    pub fn get(&self, key: &str) -> &str {
        self.fields.get(key).map_or("", |f| f.text.as_str())
    }

    /// The trimmed text, when there is any.
    pub fn filled(&self, key: &str) -> Option<String> {
        Some(self.get(key).trim().to_string()).filter(|t| !t.is_empty())
    }

    pub fn set(&mut self, key: &str, text: impl Into<String>) {
        self.fields.insert(key.into(), TextEdit::new(text));
    }

    pub fn edit(&mut self, key: &str) -> &mut TextEdit {
        self.fields.entry(key.into()).or_default()
    }

    pub fn field(&self, key: &str) -> Option<&TextEdit> {
        self.fields.get(key)
    }

    /// Forgets every field whose key starts with `prefix`.
    pub fn forget(&mut self, prefix: &str) {
        self.fields.retain(|key, _| !key.starts_with(prefix));
    }

    pub fn fold(&mut self, key: &str) {
        if !self.unfolded.remove(key) {
            self.unfolded.insert(key.into());
        }
    }
}

type Done = Box<dyn FnOnce(&mut State) + Send>;

/// A question before something that cannot be taken back.
pub struct Question {
    pub title: String,
    pub detail: String,
    pub yes: String,
    pub grave: bool,
    pub then: Done,
}

pub enum Dialog {
    /// A dialog an area draws; it reads what it needs from the state.
    View(fn(&State) -> El),
    Question(Question),
}

impl State {
    pub fn show(&mut self, dialog: fn(&State) -> El) {
        self.end_preview();
        self.dialog = Some(Dialog::View(dialog));
    }

    /// Asks first; `then` runs only on yes. `grave` marks what cannot be undone.
    pub fn confirm(
        &mut self,
        title: impl Into<String>,
        detail: impl Into<String>,
        yes: impl Into<String>,
        grave: bool,
        then: impl FnOnce(&mut State) + Send + 'static,
    ) {
        self.dialog = Some(Dialog::Question(Question {
            title: title.into(),
            detail: detail.into(),
            yes: yes.into(),
            grave,
            then: Box::new(then),
        }));
    }

    pub fn answer_yes(&mut self) {
        if let Some(Dialog::Question(question)) = self.dialog.take() {
            (question.then)(self);
        }
    }

    /// Stops a trailer that a dialog played. The media tab's belong to a game and go on.
    fn end_preview(&mut self) {
        if self.theatre.game.is_empty() {
            self.theatre.clear();
        }
    }

    pub fn close_dialog(&mut self) {
        self.end_preview();
        self.dialog = None;
        self.form.open = None;
        // What was typed in a dialog goes with it, passphrases above all.
        self.form.forget("dialog.");
    }
}
