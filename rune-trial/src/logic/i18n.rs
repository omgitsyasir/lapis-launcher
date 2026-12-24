//! Lightweight string catalog for Lapis Launcher chrome and settings.
//!
//! Coverage is intentionally pragmatic: main navigation, top bar, settings
//! headings, Appearance controls, onboarding, toast center, and common buttons.
//! Feature-heavy panels (detail tabs, install wizard, Discord editors) remain
//! English for now; add keys here and replace literals incrementally.

use std::sync::atomic::{AtomicU8, Ordering};

/// Supported interface languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    English,
    Spanish,
}

impl Lang {
    /// All selectable languages in display order.
    pub const ALL: &'static [Lang] = &[Lang::English, Lang::Spanish];

    /// Preference identifier stored in `UiPrefs.language`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
        }
    }

    /// Parse a stored preference value, defaulting to English.
    pub fn from_pref(raw: &str) -> Self {
        match raw {
            "es" | "es-ES" => Self::Spanish,
            _ => Self::English,
        }
    }

    /// Human-readable name shown in the language picker.
    pub fn label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Spanish => "Español",
        }
    }
}

static ACTIVE_LANG: AtomicU8 = AtomicU8::new(0);

/// Updates the active interface language used by [`tr`].
pub fn set_language(lang: Lang) {
    ACTIVE_LANG.store(
        match lang {
            Lang::English => 0,
            Lang::Spanish => 1,
        },
        Ordering::Relaxed,
    );
}

/// Returns the currently active language.
pub fn active_language() -> Lang {
    match ACTIVE_LANG.load(Ordering::Relaxed) {
        1 => Lang::Spanish,
        _ => Lang::English,
    }
}

struct Entry {
    key: &'static str,
    en: &'static str,
    es: &'static str,
}

const CATALOG: &[Entry] = &[
    Entry {
        key: "nav.home",
        en: "Home",
        es: "Inicio",
    },
    Entry {
        key: "nav.library",
        en: "Library",
        es: "Biblioteca",
    },
    Entry {
        key: "nav.installed",
        en: "Installed",
        es: "Instalados",
    },
    Entry {
        key: "nav.discover",
        en: "Discover",
        es: "Descubrir",
    },
    Entry {
        key: "nav.saves",
        en: "Saves",
        es: "Guardados",
    },
    Entry {
        key: "nav.stats",
        en: "Stats",
        es: "Estadísticas",
    },
    Entry {
        key: "nav.extensions",
        en: "Extensions",
        es: "Extensiones",
    },
    Entry {
        key: "nav.settings",
        en: "Settings",
        es: "Ajustes",
    },
    Entry {
        key: "topbar.search",
        en: "Search games & actions…",
        es: "Buscar juegos y acciones…",
    },
    Entry {
        key: "topbar.sync",
        en: "Sync",
        es: "Sincronizar",
    },
    Entry {
        key: "topbar.syncing",
        en: "Syncing…",
        es: "Sincronizando…",
    },
    Entry {
        key: "topbar.activity",
        en: "Activity & notifications",
        es: "Actividad y notificaciones",
    },
    Entry {
        key: "settings.title",
        en: "Settings",
        es: "Ajustes",
    },
    Entry {
        key: "settings.subtitle",
        en: "Preferences, sync & profile",
        es: "Preferencias, sincronización y perfil",
    },
    Entry {
        key: "settings.appearance",
        en: "Appearance",
        es: "Apariencia",
    },
    Entry {
        key: "settings.general",
        en: "General & Play",
        es: "General y juego",
    },
    Entry {
        key: "settings.library_saves",
        en: "Library & Saves",
        es: "Biblioteca y guardados",
    },
    Entry {
        key: "settings.processors",
        en: "Executable Processors",
        es: "Procesadores de ejecutables",
    },
    Entry {
        key: "settings.server_sync",
        en: "Server & Cloud Sync",
        es: "Servidor y sincronización",
    },
    Entry {
        key: "settings.steam_profile",
        en: "Steam & Profile",
        es: "Steam y perfil",
    },
    Entry {
        key: "settings.discord",
        en: "Discord",
        es: "Discord",
    },
    Entry {
        key: "settings.storage",
        en: "Storage",
        es: "Almacenamiento",
    },
    Entry {
        key: "settings.about",
        en: "About",
        es: "Acerca de",
    },
    Entry {
        key: "appearance.heading",
        en: "Appearance",
        es: "Apariencia",
    },
    Entry {
        key: "appearance.subtitle",
        en: "Customize Lapis Launcher's surface palette, accent behavior, and visual contrast.",
        es: "Personaliza la paleta, el acento y el contraste visual de Lapis Launcher.",
    },
    Entry {
        key: "appearance.theme_title",
        en: "Theme Preset",
        es: "Tema",
    },
    Entry {
        key: "appearance.theme_desc",
        en: "Changes take effect immediately across all surfaces and semantic badges.",
        es: "Los cambios se aplican al instante en toda la interfaz.",
    },
    Entry {
        key: "appearance.accent_title",
        en: "Accent Color",
        es: "Color de acento",
    },
    Entry {
        key: "appearance.accent_desc",
        en: "Pick from 12 distinct highlight colors across buttons, active bars, and focus rings.",
        es: "Elige entre 12 colores para botones, barras activas y anillos de enfoque.",
    },
    Entry {
        key: "appearance.reduce_motion",
        en: "Reduce Motion",
        es: "Reducir movimiento",
    },
    Entry {
        key: "appearance.reduce_motion_desc",
        en: "Shortens page, panel, toast and sidebar transitions for motion sensitivity or maximum snappiness.",
        es: "Acorta las transiciones de páginas, paneles y avisos.",
    },
    Entry {
        key: "appearance.ui_scale",
        en: "UI Scale",
        es: "Escala de interfaz",
    },
    Entry {
        key: "appearance.ui_scale_desc",
        en: "Adjust interface scaling for maximized or high-DPI screens (Ctrl +, Ctrl -, Ctrl 0).",
        es: "Ajusta la escala para pantallas de alta densidad (Ctrl +, Ctrl -, Ctrl 0).",
    },
    Entry {
        key: "appearance.high_contrast",
        en: "High Contrast",
        es: "Alto contraste",
    },
    Entry {
        key: "appearance.high_contrast_desc",
        en: "Strengthens borders, muted text, and focus rings for better readability.",
        es: "Refuerza bordes, texto secundario y anillos de enfoque.",
    },
    Entry {
        key: "appearance.compact",
        en: "Compact Mode",
        es: "Modo compacto",
    },
    Entry {
        key: "appearance.compact_desc",
        en: "Tightens spacing and text scale across the whole shell.",
        es: "Reduce el espaciado y la escala de texto en toda la aplicación.",
    },
    Entry {
        key: "appearance.radius",
        en: "Corner Rounding",
        es: "Redondeo de esquinas",
    },
    Entry {
        key: "appearance.radius_desc",
        en: "Controls the shared radius tokens used by cards, dialogs, and controls.",
        es: "Controla el radio compartido de tarjetas, diálogos y controles.",
    },
    Entry {
        key: "appearance.ambient",
        en: "Ambient Background",
        es: "Fondo ambiental",
    },
    Entry {
        key: "appearance.ambient_desc",
        en: "Adds a subtle accent glow and translucent sidebar/top bar over the backdrop.",
        es: "Añade un brillo sutil y barras translúcidas sobre el fondo.",
    },
    Entry {
        key: "appearance.language",
        en: "Language",
        es: "Idioma",
    },
    Entry {
        key: "appearance.language_desc",
        en: "Translates main navigation, settings headings, and core controls.",
        es: "Traduce la navegación principal, los ajustes y los controles básicos.",
    },
    Entry {
        key: "appearance.sidebar",
        en: "Sidebar Sections",
        es: "Secciones de la barra lateral",
    },
    Entry {
        key: "appearance.sidebar_desc",
        en: "Show, hide, and reorder navigation items. Collapse behavior is preserved.",
        es: "Muestra, oculta y reordena la navegación. Se conserva el modo contraído.",
    },
    Entry {
        key: "appearance.shortcuts",
        en: "Keyboard Shortcuts",
        es: "Atajos de teclado",
    },
    Entry {
        key: "appearance.shortcuts_desc",
        en: "Global keys work anywhere; library navigation works when the library has focus.",
        es: "Las teclas globales funcionan siempre; la navegación de biblioteca requiere enfoque.",
    },
    Entry {
        key: "common.reset",
        en: "Reset",
        es: "Restablecer",
    },
    Entry {
        key: "common.close",
        en: "Close",
        es: "Cerrar",
    },
    Entry {
        key: "common.cancel",
        en: "Cancel",
        es: "Cancelar",
    },
    Entry {
        key: "common.save",
        en: "Save",
        es: "Guardar",
    },
    Entry {
        key: "common.copy",
        en: "Copy",
        es: "Copiar",
    },
    Entry {
        key: "common.export",
        en: "Export",
        es: "Exportar",
    },
    Entry {
        key: "common.skip",
        en: "Skip",
        es: "Omitir",
    },
    Entry {
        key: "common.next",
        en: "Next",
        es: "Siguiente",
    },
    Entry {
        key: "common.back",
        en: "Back",
        es: "Atrás",
    },
    Entry {
        key: "common.finish",
        en: "Finish",
        es: "Finalizar",
    },
    Entry {
        key: "onboarding.title",
        en: "Welcome to Lapis Launcher",
        es: "Bienvenido a Lapis Launcher",
    },
    Entry {
        key: "onboarding.subtitle",
        en: "A quick setup tour. You can skip and change everything later in Settings.",
        es: "Un recorrido rápido de configuración. Puedes omitirlo y cambiar todo en Ajustes.",
    },
    Entry {
        key: "onboarding.data_title",
        en: "Data Folder",
        es: "Carpeta de datos",
    },
    Entry {
        key: "onboarding.data_desc",
        en: "Library metadata, caches, tools, and preferences live here. Portable mode stores them beside the executable.",
        es: "Aquí se guardan metadatos, cachés, herramientas y preferencias. El modo portátil los guarda junto al ejecutable.",
    },
    Entry {
        key: "onboarding.steam_title",
        en: "Steam Identity",
        es: "Identidad de Steam",
    },
    Entry {
        key: "onboarding.steam_desc",
        en: "Choose the emulator account name and Steam ID used for generated profiles.",
        es: "Elige el nombre de cuenta y Steam ID usados en los perfiles generados.",
    },
    Entry {
        key: "onboarding.discord_title",
        en: "Discord App ID",
        es: "ID de aplicación de Discord",
    },
    Entry {
        key: "onboarding.discord_desc",
        en: "Optional Application ID for Rich Presence. You can also use the bundled lapis-discord defaults.",
        es: "ID opcional para Rich Presence. También puedes usar los valores de lapis-discord.",
    },
    Entry {
        key: "onboarding.tools_title",
        en: "Executable Processors",
        es: "Procesadores de ejecutables",
    },
    Entry {
        key: "onboarding.tools_desc",
        en: "Steamless can unpack DRM-protected executables per game. Install or manage tools from Settings.",
        es: "Steamless puede desempaquetar ejecutables protegidos por juego. Instala o gestiona herramientas en Ajustes.",
    },
    Entry {
        key: "toast_center.title",
        en: "Notifications",
        es: "Notificaciones",
    },
    Entry {
        key: "toast_center.empty",
        en: "No notifications yet.",
        es: "Aún no hay notificaciones.",
    },
    Entry {
        key: "toast_center.clear",
        en: "Clear history",
        es: "Borrar historial",
    },
    Entry {
        key: "library.cursor_hint",
        en: "Arrows move · Enter opens · Space plays · F favorites · Ctrl+F search",
        es: "Flechas mueven · Enter abre · Espacio juega · F favoritos · Ctrl+F buscar",
    },
];

/// Looks up `key` in the catalog for `lang`.
pub fn lookup(lang: Lang, key: &'static str) -> &'static str {
    for entry in CATALOG {
        if entry.key == key {
            return match lang {
                Lang::English => entry.en,
                Lang::Spanish => entry.es,
            };
        }
    }
    "?"
}

/// Translates a catalog key using the active interface language.
pub fn tr(key: &'static str) -> &'static str {
    lookup(active_language(), key)
}

/// `english` as written, or the catalogue's words in another language.
pub fn or<'a>(english: &'a str, key: &'static str) -> &'a str
where
    'static: 'a,
{
    match active_language() {
        Lang::English => english,
        _ => tr(key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_unique_keys_and_translations() {
        assert!(CATALOG.len() > 30);
        for (idx, entry) in CATALOG.iter().enumerate() {
            assert!(!entry.en.is_empty());
            assert!(!entry.es.is_empty());
            for other in &CATALOG[idx + 1..] {
                assert_ne!(entry.key, other.key);
            }
        }
    }

    #[test]
    fn language_pref_round_trip() {
        for &lang in Lang::ALL {
            assert_eq!(Lang::from_pref(lang.as_str()), lang);
        }
        assert_eq!(Lang::from_pref("unknown"), Lang::English);
        assert_eq!(lookup(Lang::Spanish, "nav.library"), "Biblioteca");
        assert_ne!(
            lookup(Lang::Spanish, "settings.title"),
            lookup(Lang::English, "settings.title")
        );
        assert_eq!(lookup(Lang::English, "missing.key"), "?");
    }
}
