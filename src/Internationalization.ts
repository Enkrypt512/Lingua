// Internationalization: one YAML dictionary per interface language, with English as the fallback.

import { load as Load_YAML } from "js-yaml";
import { Languages } from "./Languages.ts";

type Dictionary = Record<string, string>;

/** Codes of every selectable interface language, in picker order. */
export let Interface_Language_Codes: string[] = Languages.map((Language) => Language.code);

/** The active interface language code. */
export let Current_Language = "en";

let Dictionaries: Record<string, Dictionary> = {};
let Loading: Promise<Record<string, Dictionary>> | null = null;

async function Load_Locale(Code: string): Promise<[string, Dictionary]> {
  let Language = Languages.find((Candidate) => Candidate.code === Code);
  if (!Language) throw new Error(`Unknown interface language: ${Code}`);

  let Response = await fetch(`./Locales/${Language.name}.yaml`);
  if (!Response.ok) {
    throw new Error(`Could not load the ${Language.name} translations (HTTP ${Response.status}).`);
  }

  let Parsed = Load_YAML(await Response.text()) as unknown;
  if (!Parsed || typeof Parsed !== "object" || Array.isArray(Parsed)) {
    throw new Error(`The ${Language.name} translations are empty.`);
  }
  return [Code, Parsed as Dictionary];
}

/** Loads every locale file once, before the first render. */
export function Load_Locales(): Promise<Record<string, Dictionary>> {
  if (Loading) return Loading;
  Loading = Promise.all(Interface_Language_Codes.map(Load_Locale)).then((Pairs) => {
    Dictionaries = Object.fromEntries(Pairs);
    return Dictionaries;
  });
  return Loading;
}

/** Translate a key, filling {{name}} placeholders from `Variables`. */
export function Translate(Key: string, Variables: Record<string, string | number> = {}): string {
  let Table = Dictionaries[Current_Language] || Dictionaries.en || {};
  let Value = Table[Key] ?? Dictionaries.en?.[Key] ?? Key;
  for (let [Name, Replacement] of Object.entries(Variables)) {
    Value = Value.replaceAll(`{${Name}}`, String(Replacement));
  }
  return Value;
}

/** Plural-aware helper: picks the `One` or `Many` form of a base key. */
export function Translate_Number(
  Base_Key: string,
  Count: number,
  Variables: Record<string, string | number> = {}
): string {
  return Translate(`${Base_Key}.${Count === 1 ? "One" : "Many"}`, { n: Count, ...Variables });
}

/** Translate every static element carrying a data-i18n attribute. */
export function Apply_Static(): void {
  document.title = Translate("Application.Title");
  for (let Element of document.querySelectorAll<HTMLElement>("[data-i18n]")) {
    let Key = Element.dataset.i18n;
    if (!Key) continue;
    if (Element.dataset.i18nHtml) Element.innerHTML = Translate(Key);
    else Element.textContent = Translate(Key);
  }
  for (let Element of document.querySelectorAll<HTMLInputElement>("[data-i18n-ph]")) {
    let Key = Element.dataset.i18nPh;
    if (Key) Element.placeholder = Translate(Key);
  }
  for (let Element of document.querySelectorAll<HTMLElement>("[data-i18n-title]")) {
    let Key = Element.dataset.i18nTitle;
    if (Key) Element.title = Translate(Key);
  }
  for (let Element of document.querySelectorAll<HTMLElement>("[data-i18n-aria]")) {
    let Key = Element.dataset.i18nAria;
    if (Key) Element.setAttribute("aria-label", Translate(Key));
  }
  let Level_Select = document.querySelector<HTMLSelectElement>("#level");
  if (Level_Select) {
    for (let Option_Element of Level_Select.options) {
      let Key = Option_Element.dataset.i18nLbl;
      if (Key) Option_Element.textContent = Translate(Key);
    }
  }
}

/** Switches the interface language and refreshes the static strings. */
export function Set_Language(Code: string, { emit: Emit = true } = {}): void {
  let Next = Interface_Language_Codes.includes(Code) ? Code : "en";
  if (Next === Current_Language) return;
  Current_Language = Next;
  if (typeof document !== "undefined") {
    document.documentElement.lang = Current_Language;
    Apply_Static();
  }
  if (Emit && typeof document !== "undefined") {
    document.dispatchEvent(new CustomEvent("i18n:change"));
  }
}
