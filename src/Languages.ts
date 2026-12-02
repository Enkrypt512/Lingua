// Test languages: `name` is sent to the model and `native` is shown in the picker.

import type { Language } from "./Types.ts";

export let Languages: Language[] = [
  { code: "ar", name: "Arabic", native: "العربية" },
  { code: "bg", name: "Bulgarian", native: "български" },
  { code: "zh", name: "Chinese", native: "中文" },
  { code: "hr", name: "Croatian", native: "hrvatski" },
  { code: "cs", name: "Czech", native: "čeština" },
  { code: "da", name: "Danish", native: "dansk" },
  { code: "nl", name: "Dutch", native: "Nederlands" },
  { code: "en", name: "English", native: "English" },
  { code: "et", name: "Estonian", native: "eesti" },
  { code: "fi", name: "Finnish", native: "suomi" },
  { code: "fr", name: "French", native: "français" },
  { code: "de", name: "German", native: "Deutsch" },
  { code: "el", name: "Greek", native: "Ελληνικά" },
  { code: "he", name: "Hebrew", native: "עברית" },
  { code: "hi", name: "Hindi", native: "हिन्दी" },
  { code: "hu", name: "Hungarian", native: "magyar" },
  { code: "id", name: "Indonesian", native: "Bahasa Indonesia" },
  { code: "it", name: "Italian", native: "italiano" },
  { code: "ja", name: "Japanese", native: "日本語" },
  { code: "ko", name: "Korean", native: "한국어" },
  { code: "lv", name: "Latvian", native: "latviešu" },
  { code: "lt", name: "Lithuanian", native: "lietuvių" },
  { code: "ms", name: "Malay", native: "Bahasa Melayu" },
  { code: "no", name: "Norwegian", native: "norsk" },
  { code: "fa", name: "Persian", native: "فارسی" },
  { code: "pl", name: "Polish", native: "polski" },
  { code: "pt", name: "Portuguese", native: "português" },
  { code: "ro", name: "Romanian", native: "română" },
  { code: "ru", name: "Russian", native: "русский" },
  { code: "sr", name: "Serbian", native: "српски" },
  { code: "sk", name: "Slovak", native: "slovenčina" },
  { code: "es", name: "Spanish", native: "español" },
  { code: "sv", name: "Swedish", native: "svenska" },
  { code: "th", name: "Thai", native: "ไทย" },
  { code: "tr", name: "Turkish", native: "Türkçe" },
  { code: "uk", name: "Ukrainian", native: "українська" },
  { code: "ur", name: "Urdu", native: "اردو" },
  { code: "vi", name: "Vietnamese", native: "Tiếng Việt" },
].sort((First, Second) => First.name.localeCompare(Second.name));

/** Option element with the language code and English name in its value. */
export function Language_Options(Selected = "en"): HTMLOptionElement[] {
  return Languages.map(
    (Language) =>
      new Option(`${Language.native} - ${Language.name}`, Language.code, false, Language.code === Selected)
  );
}

export function Language_Name(Code: string): string {
  let Language = Languages.find((Candidate) => Candidate.code === Code);
  return Language ? Language.name : "";
}
