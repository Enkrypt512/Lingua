// Shared data shapes exchanged between the interface, the bridge and the Rust commands.

export interface Settings {
  userInterfaceLanguage: string;
  language: string;
  languageName: string;
  provider: string;
  keys: Record<string, string>;
  baseUniformResourceLocators: Record<string, string>;
  models: Record<string, string>;
  count: number;
  // Question categories the test may use; at least one is always selected.
  categories: string[];
  style: string;
  level: string;
  timed: boolean;
  minutes: number;
  passageLines: number;
  useNotes: boolean;
  notes: string;
}

export interface Question {
  id: number;
  category: string;
  level: string;
  passage: string | null;
  text: string;
  options: string[];
  correctIndex: number;
  explanation: string;
}

export interface Provider_Configuration {
  id: string;
  applicationProgrammingInterfaceKey: string;
  baseUniformResourceLocator: string;
  model: string;
}

export interface Generate_Request {
  count: number;
  categories: string[];
  style: string;
  level: string;
  passageLines: number;
  language: string;
  languageName: string;
  useNotes: boolean;
  notes: string;
  provider: Provider_Configuration;
}

export interface Progress {
  done: number;
  total: number;
  phase: string;
}

export interface Provider_Metadata_Value {
  id: string;
  labelKey: string;
  keyHintKey: string;
  modelHintKey: string;
  keyUniformResourceLocatorKey: string;
  needsKey: boolean;
  customBaseUniformResourceLocator: boolean;
  defaultModel: string;
  models: string[];
}

export interface Result_Detail {
  q: Question;
  picked: number | null;
  skipped: boolean;
  ok: boolean;
}

export interface Result {
  details: Result_Detail[];
  correct: number;
  wrong: number;
  skipped: number;
  pct: number;
  elapsed: number;
}

export interface Language {
  code: string;
  name: string;
  native: string;
}
