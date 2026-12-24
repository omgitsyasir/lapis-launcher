//! Privacy rules: a tag or collection that lowers what friends see.

use std::collections::BTreeSet;

use rune::{El, Tx, col, el, row, spacer, text};
use serde_json::Value;

use super::options::word_button;
use super::{Scope, keep};
use crate::icons;
use crate::logic::discord_checks::validate_rule;
use crate::logic::discord_config::{DiscordRule, MAX_RULES, load};
use crate::logic::discord_options::PRIVACY;
use crate::logic::discord_preview_parts::privacy_label;
use crate::logic::discord_write::rules_value;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const VALUE: &str = "discord.rule";
const SUGGESTIONS: usize = 10;

pub struct Draft {
    pub kind: String,
    pub privacy: String,
    pub wrong: Option<String>,
}

impl Default for Draft {
    fn default() -> Draft {
        Draft {
            kind: "tag".into(),
            privacy: "generic".into(),
            wrong: None,
        }
    }
}

fn rules(s: &State) -> Vec<DiscordRule> {
    load(&Value::Object(s.areas.discord.all.shown.clone()))
        .form
        .rules
}

fn save(s: &mut State, rules: &[DiscordRule]) {
    keep::change(s, Scope::All, |map| {
        let value = rules_value(rules, map);
        map.insert("rules".into(), value);
    });
}

fn same(a: &DiscordRule, b: &DiscordRule) -> bool {
    // The extension compares tags without regard to case, collections exactly.
    a.kind == b.kind
        && match a.kind.as_str() {
            "tag" => a.value.to_lowercase() == b.value.to_lowercase(),
            _ => a.value == b.value,
        }
}

pub(super) fn add(s: &mut State) {
    let draft = &s.areas.discord.rule;
    let made = validate_rule(&draft.kind, s.form.get(VALUE), &draft.privacy);
    let mut rules = rules(s);
    let wrong = match made {
        Err(wrong) => Some(wrong),
        Ok(rule) if rules.iter().any(|r| same(r, &rule)) => Some(format!(
            "There is a rule for “{}” already. Remove it first to change it.",
            rule.value
        )),
        Ok(_) if rules.len() >= MAX_RULES => {
            Some(format!("There are {MAX_RULES} rules, which is the most."))
        }
        Ok(rule) => {
            rules.push(rule);
            None
        }
    };
    if wrong.is_none() {
        save(s, &rules);
        s.form.set(VALUE, "");
    }
    s.areas.discord.rule.wrong = wrong;
}

pub(super) fn remove(s: &mut State, at: usize) {
    let mut rules = rules(s);
    if at < rules.len() {
        rules.remove(at);
        save(s, &rules);
    }
}

/// Tags or collections of the library that have no rule yet; the most used tags first.
fn suggestions(s: &State, rules: &[DiscordRule]) -> Vec<String> {
    let kind = s.areas.discord.rule.kind.as_str();
    let names: Vec<String> = if kind == "tag" {
        let index = crate::areas::library::memo::index(s);
        index.tags().iter().map(|(tag, _)| tag.clone()).collect()
    } else {
        let all = s.entities.values().flat_map(|g| &g.metadata.collections);
        all.cloned().collect::<BTreeSet<_>>().into_iter().collect()
    };
    let new = |value: &String| {
        let rule = DiscordRule {
            kind: kind.into(),
            value: value.clone(),
            privacy: String::new(),
        };
        !rules.iter().any(|r| same(r, &rule))
    };
    names.into_iter().filter(new).take(SUGGESTIONS).collect()
}

fn existing(rules: &[DiscordRule]) -> El {
    if rules.is_empty() {
        return note("No rules yet. Every game follows “How much friends see”.");
    }
    let mut list = col().w_full().gap(6.0);
    for (at, rule) in rules.iter().enumerate() {
        let kind = match rule.kind.as_str() {
            "tag" => "Tag",
            _ => "Collection",
        };
        let words = format!(
            "{kind} “{}”: friends see at most “{}”",
            rule.value,
            privacy_label(&rule.privacy)
        );
        list = list.child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(text(words).font(BODY).color(ink()).wrap().shrink())
                .child(spacer())
                .child(
                    word_button(&format!("discord-rule-{at}"), "Remove", move |s| {
                        remove(s, at);
                    })
                    .label(format!("Remove the rule for {}", rule.value)),
                ),
        );
    }
    list
}

pub fn card(s: &State) -> El {
    let draft = &s.areas.discord.rule;
    let rules = rules(s);
    let kinds = choice(
        "discord-rule-kind",
        &[("tag", "Tag"), ("collection", "Collection")],
        &draft.kind,
        |s, kind| s.areas.discord.rule.kind = kind.into(),
    );
    let levels = choice(
        "discord-rule-privacy",
        PRIVACY,
        &draft.privacy,
        |s, level| {
            s.areas.discord.rule.privacy = level.into();
        },
    );
    let name = field_enter(
        s,
        VALUE,
        "Name of the tag or collection",
        |s, _: &mut Tx| {
            add(s);
        },
    );
    let mut card = section("Privacy rules")
        .child(note(
            "Show less for games with a certain tag or in a certain collection. When several match, the strictest counts. A rule never shows more than you chose above.",
        ))
        .child(existing(&rules))
        .child(el().w_full().h(1.0).fill(edge()))
        .child(
            col()
                .w_full()
                .pt(6.0)
                .gap(14.0)
                .child(labelled("Games with this", "", kinds))
                .child(labelled("Name", "", name)),
        );
    let known = suggestions(s, &rules);
    if !known.is_empty() {
        let mut row = row().w_full().flex_wrap().gap(6.0);
        for (at, value) in known.into_iter().enumerate() {
            let label = value.clone();
            row = row.child(word_button(
                &format!("discord-suggest-{at}"),
                &label,
                move |s| s.form.set(VALUE, value.clone()),
            ));
        }
        card = card.child(row);
    }
    card = card.child(
        col()
            .w_full()
            .py(6.0)
            .child(labelled("Friends see at most", "", levels)),
    );
    if let Some(wrong) = &draft.wrong {
        card = card.child(text(wrong.clone()).font(LABEL).color(amber()).wrap());
    }
    card.child(row().child(button("discord-rule-add", &icons::ADD, "Add the rule").on_press(add)))
}
