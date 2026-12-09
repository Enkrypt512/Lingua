// Access layer: Tauri commands inside the application, simulated generation in a browser.

import { Demonstration_Questions } from "./Demonstration Questions.ts";
import { Interface_Language_Codes } from "./Internationalization.ts";
import type { Generate_Request, Progress, Question, Settings } from "./Types.ts";

declare global {
  var __TAURI__: any;
}

let Tauri_Global = globalThis.__TAURI__;

export let Is_Tauri_Application = Boolean(
  Tauri_Global && Tauri_Global.core && typeof Tauri_Global.core.invoke === "function"
);

export let Provider_Identifiers: string[] = ["gemini", "openai", "anthropic", "ollama"];

/** Every selectable question category, in display order. */
export let Category_Identifiers: string[] = [
  "grammar",
  "vocabulary",
  "conjugation",
  "comprehension",
  "culture",
];

export let Default_Settings: Settings = {
  userInterfaceLanguage: "en",
  language: "en",
  languageName: "English",
  provider: "gemini",
  keys: {},
  baseUniformResourceLocators: {},
  models: {},
  count: 20,
  categories: [...Category_Identifiers],
  style: "exercises",
  level: "tous",
  timed: false,
  minutes: 0,
  passageLines: 3,
  useNotes: false,
  notes: "",
};

let Local_Storage_Key = "lingua-settings";

let Legacy_Categories: Record<string, string> = {
  grammaire: "grammar",
  vocabulaire: "vocabulary",
  conjugaison: "conjugation",
  comprehension: "comprehension",
  culture: "culture",
};

/**
 * Reads the category selection, accepting the old single `category` field and the French
 * identifiers of the first release. "Mixed" no longer exists, so it means every category.
 */
function Normalize_Categories(Raw_Categories: unknown, Legacy_Category: unknown): string[] {
  let Values: string[] = Array.isArray(Raw_Categories)
    ? Raw_Categories.filter((Value): Value is string => typeof Value === "string")
    : [];
  if (!Values.length && typeof Legacy_Category === "string") Values = [Legacy_Category];
  if (Values.some((Value) => Value === "mixed" || Value === "mixte")) {
    return [...Category_Identifiers];
  }
  let Chosen = new Set(
    Values.map((Value) => Legacy_Categories[Value] || Value).filter((Value) =>
      Category_Identifiers.includes(Value)
    )
  );
  if (!Chosen.size) return [...Category_Identifiers];
  return Category_Identifiers.filter((Value) => Chosen.has(Value));
}

/** Fills defaults, converts the old single-field formats and maps old category identifiers. */
export function Normalize_Settings(Raw_Settings: Record<string, unknown> | null | undefined): Settings {
  let Settings_Value = { ...Default_Settings, ...(Raw_Settings || {}) } as Settings & Record<string, unknown>;
  Settings_Value.keys = { ...(Settings_Value.keys || {}) };
  Settings_Value.baseUniformResourceLocators = { ...(Settings_Value.baseUniformResourceLocators || {}) };
  Settings_Value.models = { ...(Settings_Value.models || {}) };

  Settings_Value.categories = Normalize_Categories(
    (Raw_Settings as Record<string, unknown> | null | undefined)?.categories,
    (Raw_Settings as Record<string, unknown> | null | undefined)?.category
  );
  delete (Settings_Value as unknown as Record<string, unknown>).category;
  if (Settings_Value.style !== "classic" && Settings_Value.style !== "exercises") {
    Settings_Value.style = "exercises";
  }
  Settings_Value.userInterfaceLanguage = Interface_Language_Codes.includes(Settings_Value.userInterfaceLanguage)
    ? Settings_Value.userInterfaceLanguage
    : "en";
  if (!Provider_Identifiers.includes(Settings_Value.provider)) Settings_Value.provider = "gemini";
  Settings_Value.language =
    typeof Settings_Value.language === "string" ? Settings_Value.language || "en" : "en";
  Settings_Value.languageName =
    typeof Settings_Value.languageName === "string" ? Settings_Value.languageName : "English";
  let Lines = parseInt(String(Settings_Value.passageLines), 10);
  Settings_Value.passageLines = Number.isNaN(Lines) ? 3 : Math.min(100, Math.max(1, Lines));
  return Settings_Value;
}

/** Turns any Tauri rejection into a readable message. */
export function Error_Text(Event: unknown): string {
  if (typeof Event === "string") return Event;
  if (Event && typeof Event === "object") {
    let Value = Event as Record<string, unknown>;
    if (typeof Value.error === "string") return Value.error;
    if (typeof Value.message === "string") return Value.message;
    try {
      return JSON.stringify(Event);
    } catch {
      /* ignore */
    }
  }
  return String(Event ?? "Unknown error");
}

export function Is_Cancel_Error(Event: unknown): boolean {
  return Error_Text(Event).includes("CANCELLED");
}

export async function Load_Settings(): Promise<Settings> {
  if (!Is_Tauri_Application) {
    try {
      let Raw_Settings = localStorage.getItem(Local_Storage_Key);
      if (Raw_Settings) return Normalize_Settings(JSON.parse(Raw_Settings));
    } catch {
      /* ignore */
    }
    return Normalize_Settings(null);
  }
  try {
    let Settings_Value = await Tauri_Global.core.invoke("Load_Settings");
    return Normalize_Settings(Settings_Value || {});
  } catch {
    return Normalize_Settings(null);
  }
}

export async function Save_Settings(Settings_Value: Settings): Promise<void> {
  if (!Is_Tauri_Application) {
    try {
      localStorage.setItem(Local_Storage_Key, JSON.stringify(Settings_Value));
    } catch {
      /* ignore */
    }
    return;
  }
  await Tauri_Global.core.invoke("Save_Settings", { value: Settings_Value });
}

/** Generates the whole test and reports progress through `On_Progress`. */
export async function Generate_Test(
  Request: Generate_Request,
  On_Progress?: (Progress_Value: Progress) => void
): Promise<Question[]> {
  if (Is_Tauri_Application) {
    let Stop_Listening = await Tauri_Global.event.listen(
      "generation-progress",
      (Progress_Event: { payload: Progress }) => {
        if (On_Progress) On_Progress(Progress_Event.payload);
      }
    );
    try {
      return await Tauri_Global.core.invoke("Generate_Test", { req: Request });
    } finally {
      try {
        Stop_Listening();
      } catch {
        /* ignore */
      }
    }
  }
  return Simulated_Generate(Request, On_Progress);
}

export function Cancel_Generation(): void {
  if (Is_Tauri_Application) {
    Tauri_Global.core.invoke("Cancel_Generation").catch(() => {});
  } else {
    Simulated_Is_Cancelled = true;
  }
}

export function Open_External(Uniform_Resource_Locator: string): void {
  if (Is_Tauri_Application) {
    let Opener_Plugin = Tauri_Global.opener || Tauri_Global.shell;
    let Function_Reference = Opener_Plugin && (Opener_Plugin.openUrl || Opener_Plugin.open);
    if (typeof Function_Reference === "function") {
      Function_Reference.call(Opener_Plugin, Uniform_Resource_Locator).catch(() => {});
      return;
    }
  }
  window.open(Uniform_Resource_Locator, "_blank", "noopener");
}

// ───────────────────────────── simulated mode ─────────────────────────────

let Simulated_Is_Cancelled = false;

let Sleep = (Milliseconds: number) => new Promise((Result_Value) => setTimeout(Result_Value, Milliseconds));

function Shuffle<Value>(Items: Value[]): Value[] {
  let Entry = [...Items];
  for (let Index = Entry.length - 1; Index > 0; Index--) {
    let Sub_Index = Math.floor(Math.random() * (Index + 1));
    [Entry[Index], Entry[Sub_Index]] = [Entry[Sub_Index], Entry[Index]];
  }
  return Entry;
}

async function Simulated_Generate(
  Request: Generate_Request,
  On_Progress?: (Progress_Value: Progress) => void
): Promise<Question[]> {
  Simulated_Is_Cancelled = false;
  let Total = Math.max(1, Math.min(100, Number(Request.count) || 20));

  let Pool: Question[] = Demonstration_Questions.map((Question) => ({
    ...Question,
    options: [...Question.options],
  }));
  let Selected_Categories = Array.isArray(Request.categories) ? Request.categories : [];
  if (Selected_Categories.length && Selected_Categories.length < Category_Identifiers.length) {
    let Filtered = Pool.filter((Question) => Selected_Categories.includes(Question.category));
    if (Filtered.length) Pool = Filtered;
  }
  if (Request.level && Request.level !== "tous") {
    let Filtered = Pool.filter((Question) => Question.level === Request.level);
    if (Filtered.length) Pool = Filtered;
  }
  Pool = Shuffle(Pool);

  let Generated_Questions: Question[] = [];
  let Batch_Count = Math.ceil(Total / 8);

  for (let Batch_Index = 0; Batch_Index < Batch_Count; Batch_Index++) {
    if (Simulated_Is_Cancelled) throw "CANCELLED";
    await Sleep(520 + Math.random() * 480);
    if (Simulated_Is_Cancelled) throw "CANCELLED";

    let Number_Value = Math.min(8, Total - Generated_Questions.length);
    for (let Index = 0; Index < Number_Value; Index++) {
      let Source_Question = Pool[(Batch_Index * 8 + Index) % Pool.length];
      // Shuffle the options so the interface is exercised like with real providers.
      let Pairs: [string, boolean][] = Source_Question.options.map((Option_Value, Option_Index) => [
        Option_Value,
        Option_Index === Source_Question.correctIndex,
      ]);
      let Shuffled = Shuffle(Pairs);
      Generated_Questions.push({
        id: Generated_Questions.length + 1,
        category: Source_Question.category,
        level: Source_Question.level,
        passage: Source_Question.passage || null,
        text: Source_Question.text,
        options: Shuffled.map(([Option_Value]) => Option_Value),
        correctIndex: Shuffled.findIndex(([, Is_Correct]) => Is_Correct),
        explanation: Source_Question.explanation,
      });
    }
    if (On_Progress) {
      On_Progress({ done: Generated_Questions.length, total: Total, phase: "generating" });
    }
  }

  await Sleep(380);
  if (Simulated_Is_Cancelled) throw "CANCELLED";
  if (On_Progress) On_Progress({ done: Total, total: Total, phase: "done" });
  return Generated_Questions;
}
