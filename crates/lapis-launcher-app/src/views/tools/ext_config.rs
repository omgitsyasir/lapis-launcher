//! Dynamic JSON-Schema configuration dialog for any extension exposing `configSchema`.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use gpui::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::{Input, InputState, Textarea, TextareaState},
    scroll::ScrollableElement,
    spinner::Spinner,
    switch::Switch,
    theme::Theme,
};
use lapis_engine::ExtensionConfigDto;
use serde_json::{Map, Value};

use crate::runtime::spawn_with_result;
use crate::state::{LauncherState, ToastTone};
use crate::widgets::status_pill;

type CloseCallback = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
enum FieldKind {
    Secret,
    Text,
    Integer,
    Boolean,
    Enum(Vec<String>),
    /// `type: "array"` with string `items`: one entry per line in a textarea.
    StringList,
}

#[derive(Clone)]
struct SchemaField {
    key: String,
    title: String,
    description: Option<String>,
    kind: FieldKind,
    secret_saved: bool,
}

/// Modal dialog that dynamically renders and saves an extension's `configSchema` settings.
pub struct ExtensionConfigDialog {
    state: Entity<LauncherState>,
    extension_id: String,
    display_name: String,
    on_close: CloseCallback,
    loading: bool,
    saving: bool,
    error: Option<String>,
    has_schema: bool,
    fields: Vec<SchemaField>,
    original_value: Map<String, Value>,
    inputs: BTreeMap<String, Entity<InputState>>,
    textareas: BTreeMap<String, Entity<TextareaState>>,
    bools: BTreeMap<String, bool>,
    enums: BTreeMap<String, String>,
}

impl ExtensionConfigDialog {
    /// Creates the configuration dialog and fetches the extension's schema and current config.
    pub fn new(
        state: Entity<LauncherState>,
        extension_id: String,
        display_name: String,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let backend = state.read(cx).backend.clone();
        let ext_id = extension_id.clone();
        let weak = cx.entity().downgrade();
        let win = window.window_handle();
        spawn_with_result(
            cx,
            async move { backend.extension_config(ext_id).await },
            move |res, cx| {
                let _ = win.update(cx, |_, window, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.loading = false;
                        match res {
                            Ok(dto) => this.populate_from_dto(dto, window, cx),
                            Err(err) => this.error = Some(err.message),
                        }
                        cx.notify();
                    });
                });
            },
        );
        Self {
            state,
            extension_id,
            display_name,
            on_close: Rc::new(on_close),
            loading: true,
            saving: false,
            error: None,
            has_schema: false,
            fields: Vec::new(),
            original_value: Map::new(),
            inputs: BTreeMap::new(),
            textareas: BTreeMap::new(),
            bools: BTreeMap::new(),
            enums: BTreeMap::new(),
        }
    }

    fn populate_from_dto(
        &mut self,
        dto: ExtensionConfigDto,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let saved_set: BTreeSet<String> = dto.secrets_set.into_iter().collect();
        if let Value::Object(obj) = dto.value {
            self.original_value = obj;
        }
        let Some(props) = dto
            .schema
            .as_ref()
            .and_then(|s| s.get("properties"))
            .and_then(Value::as_object)
        else {
            self.has_schema = false;
            return;
        };
        self.has_schema = !props.is_empty();
        for (key, prop) in props {
            let Some(field) = parse_field(key, prop, &saved_set) else {
                continue;
            };
            let current = self.original_value.get(key);
            match &field.kind {
                FieldKind::Secret => {
                    let placeholder = if field.secret_saved {
                        "Saved — enter a new value to replace…"
                    } else {
                        "Enter secret value…"
                    };
                    let input = cx.new(|cx| {
                        let mut s = InputState::new(window, cx).masked(true);
                        s.set_placeholder(placeholder, window, cx);
                        s
                    });
                    self.inputs.insert(key.clone(), input);
                }
                FieldKind::Text => {
                    let initial = current
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string();
                    let input = cx.new(|cx| {
                        let mut s = InputState::new(window, cx);
                        if !initial.is_empty() {
                            s.set_value(initial, window, cx);
                        }
                        s
                    });
                    self.inputs.insert(key.clone(), input);
                }
                FieldKind::Integer => {
                    let initial = current
                        .and_then(|v| v.as_i64().map(|n| n.to_string()))
                        .unwrap_or_default();
                    let input = cx.new(|cx| {
                        let mut s = InputState::new(window, cx);
                        if !initial.is_empty() {
                            s.set_value(initial, window, cx);
                        }
                        s
                    });
                    self.inputs.insert(key.clone(), input);
                }
                FieldKind::Boolean => {
                    let initial = current
                        .and_then(Value::as_bool)
                        .or_else(|| prop.get("default").and_then(Value::as_bool))
                        .unwrap_or(false);
                    self.bools.insert(key.clone(), initial);
                }
                FieldKind::Enum(opts) => {
                    let initial = current
                        .and_then(Value::as_str)
                        .or_else(|| prop.get("default").and_then(Value::as_str))
                        .map(str::to_string)
                        .or_else(|| opts.first().cloned())
                        .unwrap_or_default();
                    self.enums.insert(key.clone(), initial);
                }
                FieldKind::StringList => {
                    let rows: Vec<String> = current
                        .and_then(Value::as_array)
                        .map(|items| {
                            items
                                .iter()
                                .filter_map(Value::as_str)
                                .map(str::to_string)
                                .collect()
                        })
                        .unwrap_or_else(|| {
                            prop.get("default")
                                .and_then(Value::as_array)
                                .map(|items| {
                                    items
                                        .iter()
                                        .filter_map(Value::as_str)
                                        .map(str::to_string)
                                        .collect()
                                })
                                .unwrap_or_default()
                        });
                    let initial = string_list_text(&rows);
                    let placeholder = format!(
                        "One value per line{}",
                        field
                            .description
                            .as_deref()
                            .and_then(|text| text
                                .contains("{appId}")
                                .then_some(" — use {appId} as the Steam App ID placeholder"))
                            .unwrap_or("")
                    );
                    let area = cx.new(|cx| {
                        let mut state = TextareaState::new(window, cx).auto_grow(2, 8);
                        state.set_placeholder(placeholder, window, cx);
                        if !initial.is_empty() {
                            state.set_value(initial, window, cx);
                        }
                        state
                    });
                    self.textareas.insert(key.clone(), area);
                }
            }
            self.fields.push(field);
        }
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut next = self.original_value.clone();
        for field in &self.fields {
            match &field.kind {
                FieldKind::Secret => {
                    if let Some(input) = self.inputs.get(&field.key) {
                        let val = input.read(cx).value().trim().to_string();
                        if !val.is_empty() {
                            next.insert(field.key.clone(), Value::String(val));
                        }
                    }
                }
                FieldKind::Text => {
                    if let Some(input) = self.inputs.get(&field.key) {
                        let val = input.read(cx).value().trim().to_string();
                        next.insert(field.key.clone(), Value::String(val));
                    }
                }
                FieldKind::Integer => {
                    if let Some(input) = self.inputs.get(&field.key) {
                        let raw = input.read(cx).value().trim().to_string();
                        if raw.is_empty() {
                            next.remove(&field.key);
                        } else if let Ok(n) = raw.parse::<i64>() {
                            next.insert(field.key.clone(), Value::from(n));
                        } else {
                            self.error = Some(format!("{} must be a whole number.", field.title));
                            cx.notify();
                            return;
                        }
                    }
                }
                FieldKind::Boolean => {
                    if let Some(b) = self.bools.get(&field.key) {
                        next.insert(field.key.clone(), Value::Bool(*b));
                    }
                }
                FieldKind::Enum(_) => {
                    if let Some(val) = self.enums.get(&field.key) {
                        next.insert(field.key.clone(), Value::String(val.clone()));
                    }
                }
                FieldKind::StringList => {
                    if let Some(area) = self.textareas.get(&field.key) {
                        let text = area.read(cx).value().to_string();
                        let items = string_list_lines(&text)
                            .into_iter()
                            .map(Value::String)
                            .collect();
                        next.insert(field.key.clone(), Value::Array(items));
                    }
                }
            }
        }

        self.saving = true;
        self.error = None;
        cx.notify();
        let (backend, state, ext_id, name, on_close, weak, win) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            self.extension_id.clone(),
            self.display_name.clone(),
            self.on_close.clone(),
            cx.entity().downgrade(),
            window.window_handle(),
        );
        spawn_with_result(
            cx,
            async move {
                backend
                    .set_extension_config(ext_id, Value::Object(next))
                    .await
            },
            move |res, cx| match res {
                Ok(_) => {
                    state.update(cx, |s, cx| {
                        s.refresh_extensions(cx);
                        s.push_toast(format!("Saved {name} settings"), ToastTone::Success, cx);
                    });
                    let _ = win.update(cx, |_, w, cx| (on_close)(w, cx));
                }
                Err(err) => {
                    let _ = weak.update(cx, |this, cx| {
                        this.saving = false;
                        this.error = Some(err.message);
                        cx.notify();
                    });
                }
            },
        );
    }

    fn render_field(
        &self,
        field: &SchemaField,
        idx: usize,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let mut col = div().flex().flex_col().gap(px(6.0)).child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(theme.colors.foreground)
                        .child(field.title.clone()),
                )
                .when(field.secret_saved, |r| {
                    r.child(status_pill("Saved in keychain", theme.colors.success))
                }),
        );
        if let Some(desc) = &field.description {
            col = col.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(desc.clone()),
            );
        }
        match &field.kind {
            FieldKind::Secret | FieldKind::Text | FieldKind::Integer => {
                if let Some(input) = self.inputs.get(&field.key) {
                    col = col.child(Input::new(input).cleanable(false));
                }
            }
            FieldKind::Boolean => {
                let checked = self.bools.get(&field.key).copied().unwrap_or(false);
                let key = field.key.clone();
                col = col.child(
                    div().flex().items_center().gap(px(8.0)).child(
                        Switch::new(("ext-cfg-bool", idx))
                            .checked(checked)
                            .on_click(cx.listener(move |this, next: &bool, _, cx| {
                                this.bools.insert(key.clone(), *next);
                                cx.notify();
                            })),
                    ),
                );
            }
            FieldKind::Enum(opts) => {
                let active = self.enums.get(&field.key).cloned().unwrap_or_default();
                let mut row = div().flex().flex_wrap().gap(px(6.0));
                for (oi, opt) in opts.iter().enumerate() {
                    let selected = *opt == active;
                    let (key, val) = (field.key.clone(), opt.clone());
                    let btn = Button::new(("ext-cfg-enum", idx * 32 + oi))
                        .with_size(Size::XSmall)
                        .label(opt.clone())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.enums.insert(key.clone(), val.clone());
                            cx.notify();
                        }));
                    row = row.child(if selected { btn.primary() } else { btn.ghost() });
                }
                col = col.child(row);
            }
            FieldKind::StringList => {
                if let Some(area) = self.textareas.get(&field.key) {
                    col = col.child(Textarea::new(area).appearance(false));
                }
            }
        }
        col
    }
}

impl Render for ExtensionConfigDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let (close_x, close_cancel) = (self.on_close.clone(), self.on_close.clone());

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(20.0))
            .py(px(16.0))
            .border_b_1()
            .border_color(theme.colors.border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_base()
                            .font_semibold()
                            .text_color(theme.colors.foreground)
                            .child(format!("{} Settings", self.display_name)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(self.extension_id.clone()),
                    ),
            )
            .child(
                Button::new("ext-cfg-close")
                    .ghost()
                    .with_size(Size::XSmall)
                    .icon(Icon::new(IconName::Close))
                    .on_click(move |_, w, cx| (close_x)(w, cx)),
            );

        let body = if self.loading {
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .py(px(24.0))
                .child(Spinner::new().with_size(Size::Small))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child("Loading extension schema…"),
                )
        } else if !self.has_schema || self.fields.is_empty() {
            div()
                .py(px(20.0))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("This extension does not declare any editable settings.")
        } else {
            let mut list = div().flex().flex_col().gap(px(14.0));
            for (i, field) in self.fields.clone().iter().enumerate() {
                list = list.child(self.render_field(field, i, &theme, cx));
            }
            list
        };

        let footer = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(8.0))
            .px(px(20.0))
            .py(px(14.0))
            .border_t_1()
            .border_color(theme.colors.border)
            .child(
                Button::new("ext-cfg-cancel")
                    .ghost()
                    .with_size(Size::Small)
                    .label("Cancel")
                    .on_click(move |_, w, cx| (close_cancel)(w, cx)),
            )
            .when(self.has_schema && !self.fields.is_empty(), |row| {
                row.child(
                    Button::new("ext-cfg-save")
                        .primary()
                        .with_size(Size::Small)
                        .loading(self.saving)
                        .disabled(self.saving || self.loading)
                        .icon(Icon::new(IconName::Check))
                        .label("Save")
                        .on_click(cx.listener(|this, _, w, cx| this.save(w, cx))),
                )
            });

        div()
            .id("ext-cfg-backdrop")
            .occlude()
            .absolute()
            .inset_0()
            .bg(gpui::black().opacity(0.62))
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.0))
            .child(
                div()
                    .w(px(540.0))
                    .max_h(px(640.0))
                    .rounded(px(12.0))
                    .border_1()
                    .border_color(theme.colors.border)
                    .bg(theme.colors.secondary)
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(header)
                    .child(
                        div()
                            .id("ext-cfg-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scrollbar()
                            .px(px(20.0))
                            .py(px(16.0))
                            .child(body)
                            .when_some(self.error.clone(), |c, err| {
                                c.child(
                                    div()
                                        .mt(px(12.0))
                                        .p(px(10.0))
                                        .rounded(px(8.0))
                                        .border_1()
                                        .border_color(theme.colors.danger.opacity(0.45))
                                        .bg(theme.colors.danger.opacity(0.10))
                                        .text_xs()
                                        .text_color(theme.colors.danger)
                                        .child(err),
                                )
                            }),
                    )
                    .child(footer),
            )
    }
}

fn parse_field(key: &str, prop: &Value, secrets_set: &BTreeSet<String>) -> Option<SchemaField> {
    let title = prop
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or(key)
        .to_string();
    let description = prop
        .get("description")
        .and_then(Value::as_str)
        .map(str::to_string);
    let ty = prop.get("type").and_then(|v| {
        v.as_str().or_else(|| {
            v.as_array()
                .and_then(|arr| arr.iter().find_map(Value::as_str))
        })
    })?;
    let format = prop.get("format").and_then(Value::as_str);
    let kind = if format == Some("secret") {
        FieldKind::Secret
    } else if let Some(arr) = prop.get("enum").and_then(Value::as_array) {
        let opts: Vec<String> = arr
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        if opts.is_empty() {
            return None;
        }
        FieldKind::Enum(opts)
    } else if ty == "array" && items_are_strings(prop) {
        FieldKind::StringList
    } else {
        match ty {
            "string" => FieldKind::Text,
            "boolean" => FieldKind::Boolean,
            "integer" => FieldKind::Integer,
            _ => return None,
        }
    };
    let secret_saved =
        matches!(kind, FieldKind::Secret) && secrets_set.contains(&format!("/{key}"));
    Some(SchemaField {
        key: key.to_string(),
        title,
        description,
        kind,
        secret_saved,
    })
}

fn items_are_strings(prop: &Value) -> bool {
    prop.get("items")
        .and_then(|items| items.get("type"))
        .is_some_and(|ty| ty.as_str() == Some("string"))
}

/// Splits a string-list textarea into trimmed, non-empty entries (order preserved).
fn string_list_lines(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Renders a string list one entry per line.
fn string_list_text(items: &[String]) -> String {
    items.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_lists_split_on_lines_and_drop_blanks() {
        assert_eq!(
            string_list_lines(" https://a/{appId}\r\n\r\n  https://b/{appId} \n"),
            vec!["https://a/{appId}", "https://b/{appId}"]
        );
        assert!(string_list_lines("  \n\n").is_empty());
        assert_eq!(
            string_list_text(&[
                "https://a/{appId}".to_owned(),
                "https://b/{appId}".to_owned()
            ]),
            "https://a/{appId}\nhttps://b/{appId}"
        );
    }

    #[test]
    fn array_of_strings_becomes_an_editable_list_field() {
        let secrets = BTreeSet::new();
        let prop = serde_json::json!({
            "type": "array",
            "items": { "type": "string" },
            "title": "Manifest endpoint URLs"
        });
        let field = parse_field("manifest_url_templates", &prop, &secrets);
        assert!(field.is_some());
        if let Some(field) = field {
            assert!(matches!(field.kind, FieldKind::StringList));
            assert_eq!(field.title, "Manifest endpoint URLs");
        }

        let object_items = serde_json::json!({
            "type": "array",
            "items": { "type": "object", "properties": {} }
        });
        assert!(parse_field("rules", &object_items, &secrets).is_none());
    }
}
