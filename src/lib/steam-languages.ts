// The languages Steam knows by API name. Mirrors the table in src-tauri/src/steam_language.rs (which also maps each name to the BCP 47 tag the engine keeps).

export const STEAM_LANGUAGES: { code: string; name: string }[] = [
  ['english', 'English'], ['german', 'German'], ['french', 'French'], ['spanish', 'Spanish (Spain)'],
  ['latam', 'Spanish (Latin America)'], ['italian', 'Italian'], ['japanese', 'Japanese'],
  ['koreana', 'Korean'], ['polish', 'Polish'], ['brazilian', 'Portuguese (Brazil)'],
  ['portuguese', 'Portuguese'], ['russian', 'Russian'], ['schinese', 'Chinese (Simplified)'],
  ['tchinese', 'Chinese (Traditional)'], ['turkish', 'Turkish'], ['ukrainian', 'Ukrainian'],
  ['dutch', 'Dutch'], ['swedish', 'Swedish'], ['danish', 'Danish'], ['norwegian', 'Norwegian'],
  ['finnish', 'Finnish'], ['czech', 'Czech'], ['hungarian', 'Hungarian'], ['thai', 'Thai'],
  ['vietnamese', 'Vietnamese'], ['arabic', 'Arabic'], ['greek', 'Greek'], ['romanian', 'Romanian'],
  ['bulgarian', 'Bulgarian'], ['indonesian', 'Indonesian'],
].map(([code, name]) => ({ code: code!, name: name! }));
