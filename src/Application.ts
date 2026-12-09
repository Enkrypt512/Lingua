// Lingua: setup, generation, quiz and results screens, driven by Translate() and the selected provider.

import {
  Category_Identifiers,
  Default_Settings,
  Error_Text,
  Generate_Test,
  Is_Cancel_Error,
  Is_Tauri_Application,
  Cancel_Generation,
  Load_Settings,
  Open_External,
  Save_Settings,
} from "./Bridge.ts";
import {
  Translate,
  Translate_Number,
  Set_Language,
  Current_Language,
  Interface_Language_Codes,
  Load_Locales,
} from "./Internationalization.ts";
import { Language_Name, Language_Options } from "./Languages.ts";
import { Provider_Metadata } from "./Providers.ts";
import type { Question, Result, Settings } from "./Types.ts";

// ───────────────────────────── helpers ─────────────────────────────

let Select = <Element_Type extends Element = HTMLElement>(
  Selected: string,
  Root_Element: ParentNode = document
): Element_Type | null => Root_Element.querySelector<Element_Type>(Selected);
let Select_All = <Element_Type extends Element = HTMLElement>(
  Selected: string,
  Root_Element: ParentNode = document
): Element_Type[] => [...Root_Element.querySelectorAll<Element_Type>(Selected)];

let Letters = ["A", "B", "C", "D"];

let Category_Keys: Record<string, string> = {
  grammar: "Category.Grammar",
  vocabulary: "Category.Vocabulary",
  conjugation: "Category.Conjugation",
  comprehension: "Category.Comprehension",
  culture: "Category.Culture",
};

let Filter_Keys: Record<string, string> = {
  all: "Filters.All",
  wrong: "Filters.Mistakes",
  right: "Filters.Correct",
  skipped: "Filters.Unanswered",
};

let Provider_Keys: Record<string, string> = {
  gemini: "Gemini",
  openai: "OpenAI",
  anthropic: "Anthropic",
  ollama: "Ollama",
};

let Category_Label = (Choice: string): string =>
  Choice && Category_Keys[Choice] ? Translate(Category_Keys[Choice]) : Choice || "";

let Icons: Record<string, string> = {
  check: '<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>',
  cross: '<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>',
  dash: '<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M5 12h14"/></svg>',
  info: '<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M12 16v-5M12 8h.01"/></svg>',
  text: '<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M4 6h16M4 12h16M4 18h10"/></svg>',
};

/** Creates a DOM element; `text` inserts raw text never HTML. */
function Create_Element(
  Tag: string,
  Attributes: Record<string, any> = {},
  ...Children: any[]
): HTMLElement {
  let Node_Element = document.createElement(Tag);
  for (let [Key_Entry, Value_Entry] of Object.entries(Attributes)) {
    if (Value_Entry == null || Value_Entry === false) continue;
    if (Key_Entry === "class") Node_Element.className = Value_Entry;
    else if (Key_Entry === "text") Node_Element.textContent = String(Value_Entry);
    else if (Key_Entry === "dataset") Object.assign(Node_Element.dataset, Value_Entry);
    else if (Key_Entry.startsWith("on")) Node_Element.addEventListener(Key_Entry.slice(2).toLowerCase(), Value_Entry);
    else Node_Element.setAttribute(Key_Entry, Value_Entry === true ? "" : Value_Entry);
  }
  for (let Child of Children.flat(4)) {
    if (Child == null || Child === false) continue;
    Node_Element.append(Child.nodeType ? Child : document.createTextNode(String(Child)));
  }
  return Node_Element;
}

function Icon(Name: string): HTMLSpanElement {
  let Span_Element = document.createElement("span");
  Span_Element.className = "ic";
  Span_Element.innerHTML = Icons[Name] || "";
  return Span_Element;
}

function Clamp_Integer(Value: unknown, Minimum: number, Maximum: number, Fallback: number): number {
  let Number_Value = parseInt(String(Value), 10);
  if (Number.isNaN(Number_Value)) return Fallback;
  return Math.min(Maximum, Math.max(Minimum, Number_Value));
}

function Format_Time(Milliseconds: number): string {
  let Total = Math.max(0, Math.round(Milliseconds / 1000));
  let Item_Value = Math.floor(Total / 60);
  let Settings_Value = Total % 60;
  return `${String(Item_Value).padStart(2, "0")}:${String(Settings_Value).padStart(2, "0")}`;
}

// ───────────────────────────── state ─────────────────────────────

interface Application_State {
  view: string;
  settings: Settings;
  categories: string[];
  style: string;
  minutesTouched: boolean;
  questions: Question[];
  answers: (number | null)[];
  current: number;
  startedAt: number;
  deadline: number;
  timerId: ReturnType<typeof setInterval> | null;
  filter: string;
  result: Result | null;
  generating: boolean;
}

let State: Application_State = {
  view: "setup",
  settings: { ...Default_Settings, categories: [...Default_Settings.categories] },
  categories: [...Category_Identifiers],
  style: "exercises",
  minutesTouched: false,
  questions: [],
  answers: [],
  current: 0,
  startedAt: 0,
  deadline: 0,
  timerId: null,
  filter: "all",
  result: null,
  generating: false,
};

let Elements: Record<string, any> = {};
let Ring_Circumference = 2 * Math.PI * 52;

/** Codes of every selectable test language (options are built in `bind`). */
let Language_Codes = Language_Options().map((Option_Value) => Option_Value.value);

// ───────────────────────────── views ─────────────────────────────

function Set_View(Name) {
  State.view = Name;
  for (let Value_Entry of ["setup", "generating", "quiz", "results"]) {
    Select(`#view-${Value_Entry}`).hidden = Value_Entry !== Name;
  }
  // Each screen has its own scroll container, so reset it to the top on switch.
  Select_All(`#view-${Name} .scroll`).forEach((Element) => {
    Element.scrollTop = 0;
  });
  Select_All(".ribbon-btn[data-nav]").forEach((Button) =>
    Button.classList.toggle("active", Button.dataset.nav === Name)
  );
}

/** Applies a category selection; an empty selection falls back to every category. */
function Set_Categories(Values: string[]) {
  let Chosen = [...new Set(Values.filter((Value) => Category_Identifiers.includes(Value)))];
  State.categories = Chosen.length ? Chosen : [...Category_Identifiers];
  Select_All("#categoryChips .chip").forEach((Choice) =>
    Choice.classList.toggle("active", State.categories.includes(Choice.dataset.value))
  );
}

/** Toggles one category, keeping at least one selected at all times. */
function Toggle_Category(Value: string) {
  if (!Category_Identifiers.includes(Value)) return;
  if (State.categories.includes(Value)) {
    if (State.categories.length === 1) return;
    Set_Categories(State.categories.filter((Entry) => Entry !== Value));
  } else {
    Set_Categories([...State.categories, Value]);
  }
}

function Set_Style(Value) {
  State.style = Value === "classic" ? "classic" : "exercises";
  Select_All("#styleChips .chip").forEach((Choice) =>
    Choice.classList.toggle("active", Choice.dataset.value === State.style)
  );
}

// ───────────────────────────── settings / form ─────────────────────────────

function Provider_Identifier() {
  let Chip = Select_All("#providerChips .chip").find((Choice) => Choice.classList.contains("active"));
  return Chip ? Chip.dataset.value : "gemini";
}

/** Reflects the selected provider in the DOM (labels, fields, model list). */
function Set_Provider_User_Interface() {
  let Identifier = Provider_Identifier();
  let Metadata = Provider_Metadata(Identifier);
  Elements.applicationProgrammingInterfaceKey.value = State.settings.keys?.[Identifier] || "";
  Elements.baseUniformResourceLocator.value = State.settings.baseUniformResourceLocators?.[Identifier] || "";
  Elements.model.value = State.settings.models?.[Identifier] || "";

  Elements.applicationProgrammingInterfaceKeyRequirement.textContent = Metadata.needsKey ? Translate("Required") : Translate("Optional");
  let Provider_Key = Provider_Keys[Identifier];
  Elements.applicationProgrammingInterfaceKey.placeholder = Translate(`Provider.${Provider_Key}.Placeholder`);
  Elements.keyHint.textContent = Translate(`Provider.${Provider_Key}.Key_Hint`);
  Elements.modelHint.textContent = Translate(`Provider.${Provider_Key}.Model_Hint`);
  let Uniform_Resource_Locator = Metadata.keyUniformResourceLocatorKey
    ? Translate(Metadata.keyUniformResourceLocatorKey)
    : "";
  Elements.getKeyLink.href = Uniform_Resource_Locator;
  Elements.getKeyLink.hidden = !Uniform_Resource_Locator;
  Elements.baseUniformResourceLocatorRow.hidden = !Metadata.customBaseUniformResourceLocator;
  Elements.applicationProgrammingInterfaceKeyField.hidden = !Metadata.needsKey;

  let List = Elements.modelList;
  List.replaceChildren();
  for (let Item_Value of Metadata.models) List.append(new Option(Item_Value, Item_Value));

  // Fill the default model when nothing is set for this provider yet.
  if (!Elements.model.value) Elements.model.value = Metadata.defaultModel;
}

function Select_Provider(Identifier) {
  State.settings.provider = Identifier;
  Select_All("#providerChips .chip").forEach((Choice) =>
    Choice.classList.toggle("active", Choice.dataset.value === Identifier)
  );
  Set_Provider_User_Interface();
  Persist();
}

function Write_Form(Settings_Value) {
  Elements.count.value = Clamp_Integer(Settings_Value.count, 1, 100, 20);
  Elements.timed.checked = !!Settings_Value.timed;
  Elements.minutes.value = Clamp_Integer(Settings_Value.minutes, 1, 180, Clamp_Integer(Settings_Value.count, 1, 100, 20));
  Set_Categories(Settings_Value.categories || []);
  Select_All("#providerChips .chip").forEach((Choice) =>
    Choice.classList.toggle("active", Choice.dataset.value === (Settings_Value.provider || "gemini"))
  );
  Elements.language.value = Language_Codes.includes(Settings_Value.language) ? Settings_Value.language : "en";
  Elements.userInterfaceLanguage.value = Interface_Language_Codes.includes(Settings_Value.userInterfaceLanguage) ? Settings_Value.userInterfaceLanguage : "en";
  Elements.notesMode.checked = !!Settings_Value.useNotes;
  Elements.notesText.value = Settings_Value.notes || "";
  Elements.passageLines.value = Clamp_Integer(Settings_Value.passageLines, 1, 100, 3);
  Set_Provider_User_Interface();
  Set_Style(Settings_Value.style || "exercises");
  Sync_Timed_User_Interface();
  Sync_Notes_User_Interface();
  Sync_Style_User_Interface();
  Refresh_Dynamic();
}

function Read_Form() {
  let Count = Clamp_Integer(Elements.count.value, 1, 100, 20);
  let Minutes = State.minutesTouched
    ? Clamp_Integer(Elements.minutes.value, 1, 180, Count)
    : Count;
  let Provider = Provider_Identifier();
  let Keys = { ...(State.settings.keys || {}) };
  let Base_Uniform_Resource_Locators = { ...(State.settings.baseUniformResourceLocators || {}) };
  let Models = { ...(State.settings.models || {}) };
  let Key = Elements.applicationProgrammingInterfaceKey.value.trim();
  let Base = Elements.baseUniformResourceLocator.value.trim();
  let Model = Elements.model.value.trim();

  if (Key) Keys[Provider] = Key;
  else delete Keys[Provider];
  if (Base) Base_Uniform_Resource_Locators[Provider] = Base;
  else delete Base_Uniform_Resource_Locators[Provider];
  if (Model) Models[Provider] = Model;
  else delete Models[Provider];

  let Language = Elements.language.value || "en";
  let Use_Notes = Elements.notesMode.checked;
  return {
    userInterfaceLanguage: Interface_Language_Codes.includes(Elements.userInterfaceLanguage.value) ? Elements.userInterfaceLanguage.value : "en",
    style: State.style || "exercises",
    provider: Provider,
    keys: Keys,
    baseUniformResourceLocators: Base_Uniform_Resource_Locators,
    models: Models,
    count: Count,
    categories: [...State.categories],
    level: Elements.level.value,
    timed: Elements.timed.checked,
    minutes: Elements.timed.checked ? Minutes : 0,
    passageLines: Clamp_Integer(Elements.passageLines.value, 1, 100, 3),
    language: Language,
    languageName: Language_Name(Language) || "English",
    useNotes: Use_Notes,
    notes: Use_Notes ? Elements.notesText.value.trim() : "",
  };
}

function Sync_Timed_User_Interface() {
  let Is_On = Elements.timed.checked;
  Elements.minutesRow.hidden = !Is_On;
  Elements.timedLabel.textContent = Is_On ? Translate("Time_Limit.Limited") : Translate("Time_Limit.Free");
  if (Is_On && !State.minutesTouched) {
    Elements.minutes.value = Clamp_Integer(Elements.count.value, 1, 100, 20);
  }
}

/** Notes mode: show the textarea and file loader; the category filter still applies. */
function Sync_Notes_User_Interface() {
  let Is_On = Elements.notesMode.checked;
  Elements.notesBlock.hidden = !Is_On;
  Elements.notesCatNote.hidden = true;
  if (!Is_On) Elements.notesFileInfo.textContent = "";
  Sync_Style_User_Interface();
}

/** Exercise style repurposes the notes as style examples, not as source. */
function Sync_Style_User_Interface() {
  if (Elements.notesStyleNote) {
    Elements.notesStyleNote.hidden = !(Elements.notesMode.checked && State.style === "exercises");
  }
}

function Persist() {
  let Settings_Value = Read_Form();
  State.settings = Settings_Value;
  Save_Settings(Settings_Value).catch(() => {});
}

function Show_Setup_Error(Message) {
  Elements.setupError.textContent = Message;
  Elements.setupError.hidden = !Message;
}

// ───────────────────────────── generation ─────────────────────────────

function Set_Generation_Status() {
  let Metadata = Provider_Metadata(Provider_Identifier());
  Elements.genStatus.textContent = Translate("Generation.Connecting", { provider: Translate(Metadata.labelKey) });
}

async function Start_Test() {
  if (State.generating) return;
  let Settings_Value = Read_Form();
  let Metadata = Provider_Metadata(Settings_Value.provider);
  if (Is_Tauri_Application && Metadata.needsKey && !Settings_Value.keys[Settings_Value.provider]) {
    Show_Setup_Error(Translate("Errors.Application_Programming_Interface_Key", { provider: Translate(Metadata.labelKey) }));
    Elements.applicationProgrammingInterfaceKey.focus();
    return;
  }
  if (Settings_Value.useNotes && !Settings_Value.notes && Settings_Value.style !== "exercises") {
    Show_Setup_Error(Translate("Errors.Notes"));
    return;
  }
  Show_Setup_Error("");
  State.settings = Settings_Value;
  Persist();

  State.generating = true;
  Elements.startBtn.disabled = true;
  Set_View("generating");
  Set_Generation_Status();
  Elements.genDone.textContent = "0";
  Elements.genTotal.textContent = String(Settings_Value.count);
  Elements.genBar.style.width = "0%";
  Elements.cancelBtn.disabled = false;
  Elements.cancelBtn.textContent = Translate("Cancel");

  try {
    let Questions = await Generate_Test(
      {
        count: Settings_Value.count,
        categories: Settings_Value.categories,
        style: Settings_Value.style,
        level: Settings_Value.level,
        passageLines: Settings_Value.passageLines,
        language: Settings_Value.language,
        languageName: Settings_Value.languageName,
        useNotes: Settings_Value.useNotes,
        notes: Settings_Value.notes,
        provider: {
          id: Settings_Value.provider,
          applicationProgrammingInterfaceKey: Settings_Value.keys[Settings_Value.provider] || (Is_Tauri_Application ? "" : "demonstration"),
          baseUniformResourceLocator: Settings_Value.baseUniformResourceLocators[Settings_Value.provider] || "",
          model: Settings_Value.models[Settings_Value.provider] || Metadata.defaultModel,
        },
      },
      On_Progress
    );
    if (!Array.isArray(Questions) || Questions.length === 0) {
      throw Translate("Errors.No_Questions");
    }
    Start_Quiz(Questions);
  } catch (Failure) {
    if (Is_Cancel_Error(Failure)) {
      Set_View("setup");
    } else {
      Set_View("setup");
      Show_Setup_Error(Error_Text(Failure));
    }
  } finally {
    State.generating = false;
    Elements.startBtn.disabled = false;
  }
}

function On_Progress(Progress_Value) {
  if (!Progress_Value) return;
  let Total = Math.max(1, Progress_Value.total || State.settings.count || 1);
  let Done = Math.min(Progress_Value.done || 0, Total);
  let Percentage = Math.round((Done / Total) * 100);
  Elements.genDone.textContent = String(Done);
  Elements.genTotal.textContent = String(Total);
  Elements.genBar.style.width = `${Percentage}%`;
  Elements.genStatus.textContent =
    Progress_Value.phase === "Done" ? Translate("Generation.Formatting") : Translate("Generation.In_Progress", { pct: Percentage });
}

// ───────────────────────────── test ─────────────────────────────

function Start_Quiz(Questions) {
  State.questions = Questions.map((Question, Index) => ({
    id: Question.id ?? Index + 1,
    category: Question.category || "vocabulary",
    level: Question.level || "B1",
    passage: (Question.passage || "").trim() || null,
    text: Question.text || "",
    options: (Question.options || []).slice(0, 4),
    correctIndex: Number.isInteger(Question.correctIndex) ? Question.correctIndex : 0,
    explanation: (Question.explanation || "").trim(),
  }));
  State.answers = new Array(State.questions.length).fill(null);
  State.current = 0;
  State.result = null;
  State.filter = "all";
  State.startedAt = Date.now();
  State.deadline = State.settings.timed
    ? State.startedAt + (State.settings.minutes || State.questions.length) * 60000
    : 0;

  Render_Navigation();
  Render_Question();
  Set_View("quiz");
  Start_Timer();
}

function Start_Timer() {
  Stop_Timer();
  State.timerId = setInterval(Tick, 250);
  Tick();
}

function Stop_Timer() {
  if (State.timerId) clearInterval(State.timerId);
  State.timerId = null;
}

function Tick() {
  let Now = Date.now();
  let Shown;
  if (State.deadline) {
    Shown = State.deadline - Now;
    if (Shown <= 0) {
      Elements.timerText.textContent = "00:00";
      Stop_Timer();
      Submit_Test(true);
      return;
    }
  } else {
    Shown = Now - State.startedAt;
  }
  Elements.timerText.textContent = Format_Time(Shown);
  let Danger_Level = State.deadline && Shown < 60000;
  Elements.pillTimer.classList.toggle("danger", Danger_Level);
  Elements.pillTimer.title = State.deadline ? Translate("Timer.Remaining") : Translate("Timer.Elapsed");
}

function Answered_Count() {
  return State.answers.reduce((Number_Value, Entry) => (Entry === null ? Number_Value : Number_Value + 1), 0);
}

function Render_Navigation() {
  let Cells = State.questions.map((Question, Index) =>
    Create_Element(
      "button",
      {
        type: "button",
        class: [
          "nav-cell",
          State.answers[Index] !== null ? "answered" : "",
          Index === State.current ? "current" : "",
        ]
          .filter(Boolean)
          .join(" "),
        onClick: () => Go_To(Index),
        title: Translate("Question", { n: Index + 1 }),
      },
      String(Index + 1)
    )
  );
  Elements.navGrid.replaceChildren(...Cells);

  let Total = State.questions.length;
  let Answered = Answered_Count();
  Elements.sideStats.textContent = Translate("Side_Statistics", { a: Answered, t: Total });
  Elements.pillProgress.textContent = `${State.current + 1} / ${Total}`;
  Elements.progressFill.style.width = `${Total ? (Answered / Total) * 100 : 0}%`;
}

function Render_Question() {
  let Index = State.current;
  let Question = State.questions[Index];
  if (!Question) return;
  let Is_Last = Index === State.questions.length - 1;

  let Tags = Create_Element(
    "div",
    { class: "q-tags" },
    Create_Element("span", { class: "tag", dataset: { cat: Question.category } }, Category_Label(Question.category)),
    Create_Element("span", { class: "tag lvl" }, Question.level),
    Create_Element(
      "span",
      { class: "tag num" },
      Translate("Question_Of", { i: Index + 1, t: State.questions.length })
    )
  );

  let Options = Create_Element(
    "div",
    { class: "options" },
    Question.options.map((Option_Element, Index_Value) =>
      Create_Element(
        "button",
        {
          type: "button",
          class: "option" + (State.answers[Index] === Index_Value ? " selected" : ""),
          "data-index": String(Index_Value),
          onClick: () => Select_Option(Index_Value),
        },
        Create_Element("span", { class: "opt-letter" }, Letters[Index_Value]),
        Create_Element("span", { class: "opt-text" }, Option_Element),
        Create_Element("span", { class: "opt-key" }, String(Index_Value + 1))
      )
    )
  );

  let Footer_Element = Create_Element(
    "div",
    { class: "q-footer" },
    Create_Element(
      "button",
      {
        type: "button",
        class: "btn ghost sm",
        onClick: () => Go_To(Index - 1),
        disabled: Index === 0,
      },
      Translate("Previous")
    ),
    Create_Element(
      "span",
      { class: "kbd-hint" },
      Create_Element("kbd", {}, "A"),
      Translate("Answer"),
      Create_Element("kbd", {}, "→"),
      Translate("Next_Short")
    ),
    Is_Last
      ? Create_Element(
          "button",
          { type: "button", class: "btn primary sm", onClick: () => Submit_Test(false) },
          Translate("Submit")
        )
      : Create_Element(
          "button",
          { type: "button", class: "btn primary sm", onClick: () => Go_To(Index + 1) },
          Translate("Next")
        )
  );

  let Parts = [Tags];
  if (Question.passage) Parts.push(Callout(Translate("Passage"), Question.passage, "type-passage"));
  Parts.push(Create_Element("h2", { class: "q-title" }, Question.text), Options, Footer_Element);

  Elements.questionArea.replaceChildren(Create_Element("div", { class: "q-block" }, Parts));
  Elements.questionArea.scrollTop = 0;
  Render_Navigation();
}

function Callout(Title, Content, Extra_Class = "") {
  return Create_Element(
    "div",
    { class: `callout ${Extra_Class}` },
    Create_Element(
      "div",
      { class: "callout-title" },
      Icon(Extra_Class.includes("Passage") ? "text" : "info"),
      Title
    ),
    Create_Element("div", { class: "callout-content" }, Create_Element("p", {}, Content))
  );
}

function Select_Option(Index_Value) {
  let Question = State.questions[State.current];
  if (!Question || Index_Value >= Question.options.length) return;
  State.answers[State.current] = Index_Value;
  Select_All(".option", Elements.questionArea).forEach((Element) =>
    Element.classList.toggle("selected", Number(Element.dataset.index) === Index_Value)
  );
  Render_Navigation();
}

function Go_To(Item_Index) {
  let Maximum = State.questions.length - 1;
  if (Maximum < 0) return;
  State.current = Math.min(Maximum, Math.max(0, Item_Index));
  Render_Question();
}

function Submit_Test(Is_Automatic) {
  if (State.view !== "quiz") return;
  let Unanswered = State.questions.length - Answered_Count();
  if (Unanswered > 0 && !Is_Automatic) {
    Open_Modal(
      Translate("Modal.Finish.Title"),
      Create_Element("p", {}, Translate_Number("Finish.Body", Unanswered)),
      [
        { label: Translate("Finish.Continue"), class: "ghost" },
        { label: Translate("Finish.Anyway"), class: "primary", onClick: Finish_Test },
      ]
    );
    return;
  }
  Finish_Test();
}

function Finish_Test() {
  Stop_Timer();
  let Details = State.questions.map((Question, Index) => ({
    q: Question,
    picked: State.answers[Index],
    skipped: State.answers[Index] === null,
    ok: State.answers[Index] === Question.correctIndex,
  }));
  let Correct = Details.filter((Detail) => Detail.ok).length;
  let Skipped = Details.filter((Detail) => Detail.skipped).length;
  let Wrong = Details.length - Correct;
  let Percentage = Details.length ? Math.round((Correct / Details.length) * 100) : 0;

  State.result = {
    details: Details,
    correct: Correct,
    wrong: Wrong,
    skipped: Skipped,
    pct: Percentage,
    elapsed: Date.now() - State.startedAt,
  };
  State.filter = "all";
  Render_Results();
  Set_View("results");
}

// ───────────────────────────── results ─────────────────────────────

function Estimated_Level(Percentage) {
  if (Percentage >= 85) return "C1";
  if (Percentage >= 75) return "B2";
  if (Percentage >= 60) return "B1";
  if (Percentage >= 45) return "A2";
  return "A1";
}

function Headline(Percentage, Number_Value, Wrong) {
  if (Wrong === 0) return Translate("Headline.Perfect", { n: Number_Value });
  if (Percentage >= 80) return Translate("Headline.Great");
  if (Percentage >= 60) return Translate("Headline.Good");
  if (Percentage >= 40) return Translate("Headline.Ok");
  return Translate("Headline.Review");
}

function Render_Results() {
  let Result_Value = State.result;
  if (!Result_Value) return;
  let Number_Value = Result_Value.details.length;

  Elements.ringPct.textContent = `${Result_Value.pct}%`;
  Elements.ring.classList.toggle("good", Result_Value.pct >= 75);
  Elements.ring.classList.toggle("bad", Result_Value.pct < 50);
  Elements.ringFg.style.strokeDashoffset = String(Ring_Circumference * (1 - Result_Value.pct / 100));

  Elements.scoreHeadline.textContent = Headline(Result_Value.pct, Number_Value, Result_Value.wrong);
  Elements.scoreSub.textContent = Translate("Score_Subtitle", {
    pct: Result_Value.pct,
    n: Number_Value,
    cat: State.settings.categories.map(Category_Label).join(" + "),
  });

  Elements.statRow.replaceChildren(
    Statistic(`${Result_Value.correct} / ${Number_Value}`, Translate("Statistics.Correct")),
    Statistic(Format_Time(Result_Value.elapsed), Translate("Statistics.Time")),
    Statistic(String(Result_Value.skipped), Translate("Statistics.Skipped"))
  );

  Elements.levelNote.replaceChildren(
    Translate("Level_Note"),
    Create_Element("b", {}, Estimated_Level(Result_Value.pct)),
    ` ${Translate("Level_Hint")}`
  );

  let Counts = {
    all: Number_Value,
    wrong: Result_Value.wrong,
    right: Result_Value.correct,
    skipped: Result_Value.skipped,
  };
  Select_All("#filters .filter").forEach((Button) => {
    let Filter = Button.dataset.filter;
    Button.classList.toggle("active", Filter === State.filter);
    Button.textContent = `${Translate(Filter_Keys[Filter])} (${Counts[Filter]})`;
  });

  Render_Corrections();
}

function Statistic(Value, Label) {
  return Create_Element("div", { class: "stat" }, Create_Element("b", {}, Value), Create_Element("span", {}, Label));
}

function Render_Corrections() {
  let Result_Value = State.result;
  if (!Result_Value) return;
  let Filtered = Result_Value.details.filter((Detail) => {
    if (State.filter === "wrong") return !Detail.ok;
    if (State.filter === "right") return Detail.ok;
    if (State.filter === "skipped") return Detail.skipped;
    return true;
  });

  if (!Filtered.length) {
    Elements.corrections.replaceChildren(
      Create_Element("div", { class: "Empty_State" }, Translate("Empty_State"))
    );
    return;
  }

  Elements.corrections.replaceChildren(...Filtered.map(Correction_Card));
}

function Correction_Card(Detail) {
  let { q: Question, picked: Picked, skipped: Skipped, ok: Is_Successful } = Detail;
  let Kind = Skipped ? "skip" : Is_Successful ? "ok" : "bad";
  let Status_Text = Skipped ? Translate("Correction.Unanswered") : Is_Successful ? Translate("Correction.Correct") : Translate("Correction.Incorrect");
  let Status_Icon = Skipped ? "dash" : Is_Successful ? "check" : "cross";

  let Head = Create_Element(
    "div",
    { class: "corr-head" },
    Create_Element("span", { class: "corr-num" }, `#${Question.id}`),
    Create_Element("span", { class: "tag", dataset: { cat: Question.category } }, Category_Label(Question.category)),
    Create_Element("span", { class: "tag lvl" }, Question.level),
    Create_Element("span", { class: `corr-status ${Kind}` }, Icon(Status_Icon), Status_Text)
  );

  let Options = Question.options.map((Option_Element, Index_Value) => {
    let Is_Correct = Index_Value === Question.correctIndex;
    let Is_Picked = Index_Value === Picked;
    let Class_Name = ["corr-opt"];
    if (Is_Correct) Class_Name.push("is-correct");
    else if (Is_Picked) Class_Name.push("is-picked");

    let Badge_Element = Is_Correct
      ? Create_Element("span", { class: "badge ok" }, Translate("Badge.Correct_Answer"))
      : Is_Picked
        ? Create_Element("span", { class: "badge bad" }, Translate("Badge.Your_Answer"))
        : null;

    return Create_Element(
      "div",
      { class: Class_Name.join(" ") },
      Create_Element("span", { class: "opt-letter" }, Letters[Index_Value]),
      Create_Element("span", { class: "opt-text" }, Option_Element),
      Badge_Element
    );
  });

  let Children = [
    Head,
    Question.passage ? Callout(Translate("Passage"), Question.passage, "type-passage") : null,
    Create_Element("p", { class: "corr-q" }, `#${Question.id}. ${Question.text}`),
    Create_Element("div", { class: "corr-opts" }, Options),
    Question.explanation ? Callout(Translate("Explanation"), Question.explanation, "type-note") : null,
  ];

  return Create_Element("article", { class: `corr ${Kind}` }, Children);
}

// ───────────────────────────── modals ─────────────────────────────

function Open_Modal(Title, Content, Actions = []) {
  Elements.modalTitle.textContent = Title;
  Elements.modalBody.replaceChildren();
  Elements.modalBody.append(typeof Content === "string" ? Create_Element("p", {}, Content) : Content);
  if (Actions.length) {
    Elements.modalBody.append(
      Create_Element(
        "div",
        { class: "modal-actions" },
        Actions.map((Entry) =>
          Create_Element(
            "button",
            {
              type: "button",
              class: `btn ${Entry.class || "ghost"}`,
              onClick: () => {
                Close_Modal();
                if (Entry.onClick) Entry.onClick();
              },
            },
            Entry.label
          )
        )
      )
    );
  }
  Elements.modal.hidden = false;
}

function Close_Modal() {
  Elements.modal.hidden = true;
  Elements.modalBody.replaceChildren();
}

function Shortcuts_Content() {
  let Rows: [string, string[], string?][] = [
    ["A / B / C / D", ["A", "B", "C", "D"]],
    ["1 - 4", ["1", "2", "3", "4"]],
    [Translate("Shortcuts.Next"), ["→"], "Enter"],
    [Translate("Shortcuts.Previous"), ["←"]],
    [Translate("Shortcuts.Close"), ["Esc"]],
  ];
  return Create_Element(
    "div",
    { class: "shortcut-list" },
    Rows.map(([Label, Keys, Extra]) =>
      Create_Element(
        "div",
        { class: "shortcut" },
        Create_Element("span", {}, Label),
        Create_Element(
          "span",
          { class: "keys" },
          Keys.map((Key_Entry) => Create_Element("kbd", {}, Key_Entry)),
          Extra ? Create_Element("kbd", {}, Extra) : null
        )
      )
    )
  );
}

function About_Content() {
  return Create_Element(
    "div",
    {},
    Create_Element("p", {}, Translate("About.Paragraph_One")),
    Create_Element("p", {}, Translate("About.Paragraph_Two")),
    Create_Element(
      "p",
      {},
      Create_Element(
        "a",
        { href: "https://aistudio.google.com/apikey", id: "aboutLink" },
        Translate("Get_Application_Programming_Interface_Key")
      ),
      ` · version 1.1.0`
    )
  );
}

// ───────────────────────────── keyboard ─────────────────────────────

function On_Key_Down(Event) {
  if (!Elements.modal.hidden) {
    if (Event.key === "Escape") Close_Modal();
    return;
  }
  if (State.view !== "quiz") return;

  let Tag = (Event.target.tagName || "").toLowerCase();
  if (Tag === "input" || Tag === "select" || Tag === "textarea") return;
  if (Event.metaKey || Event.ctrlKey || Event.altKey) return;

  let Key = Event.key.toLowerCase();
  let Letter_Index = ["a", "b", "c", "d"].indexOf(Key);
  let Digit_Index = ["1", "2", "3", "4"].indexOf(Key);

  if (Letter_Index >= 0 || Digit_Index >= 0) {
    Event.preventDefault();
    Select_Option(Letter_Index >= 0 ? Letter_Index : Digit_Index);
    return;
  }
  if (Event.key === "ArrowRight" || Event.key === "Enter") {
    Event.preventDefault();
    if (State.current >= State.questions.length - 1) Submit_Test(false);
    else Go_To(State.current + 1);
    return;
  }
  if (Event.key === "ArrowLeft") {
    Event.preventDefault();
    Go_To(State.current - 1);
  }
}

// ───────────────────────────── dynamic refresh on language change ─────────────────────────────

function Refresh_Dynamic() {
  if (State.questions.length) {
    Render_Question();
  } else if (State.view === "results" && State.result) {
    Render_Results();
  }
  if (State.view === "generating") Set_Generation_Status();
  if (State.view === "setup") Sync_Timed_User_Interface();
}

// ───────────────────────────── initialisation ─────────────────────────────

function Bind() {
  Elements.applicationProgrammingInterfaceKeyField = Select("#applicationProgrammingInterfaceKeyField");
  Elements.applicationProgrammingInterfaceKey = Select("#applicationProgrammingInterfaceKey");
  Elements.applicationProgrammingInterfaceKeyRequirement = Select("#applicationProgrammingInterfaceKeyRequirement");
  Elements.baseUniformResourceLocator = Select("#baseUniformResourceLocator");
  Elements.baseUniformResourceLocatorRow = Select("#baseUniformResourceLocatorRow");
  Elements.keyHint = Select("#keyHint");
  Elements.getKeyLink = Select("#getKeyLink");
  Elements.model = Select("#model");
  Elements.modelList = Select("#modelList");
  Elements.modelHint = Select("#modelHint");
  Elements.language = Select("#language");
  Elements.userInterfaceLanguage = Select("#userInterfaceLanguage");
  Elements.count = Select("#count");
  Elements.level = Select("#level");
  Elements.timed = Select("#timed");
  Elements.minutes = Select("#minutes");
  Elements.minutesRow = Select("#minutesRow");
  Elements.timedLabel = Select("#timedLabel");
  Elements.passageLines = Select("#passageLines");
  Elements.setupError = Select("#setupError");
  Elements.startBtn = Select("#startBtn");
  Elements.styleChips = Select("#styleChips");
  Elements.notesStyleNote = Select("#notesStyleNote");
  Elements.notesMode = Select("#notesMode");
  Elements.notesBlock = Select("#notesBlock");
  Elements.notesText = Select("#notesText");
  Elements.notesFile = Select("#notesFile");
  Elements.loadNotesBtn = Select("#loadNotesBtn");
  Elements.notesFileInfo = Select("#notesFileInfo");
  Elements.notesCatNote = Select("#notesCatNote");

  Elements.genStatus = Select("#genStatus");
  Elements.genDone = Select("#genDone");
  Elements.genTotal = Select("#genTotal");
  Elements.genBar = Select("#genBar");
  Elements.cancelBtn = Select("#cancelBtn");

  Elements.questionArea = Select("#questionArea");
  Elements.navGrid = Select("#navGrid");
  Elements.sideStats = Select("#sideStats");
  Elements.pillProgress = Select("#pillProgress");
  Elements.pillTimer = Select("#pillTimer");
  Elements.timerText = Select("#timerText");
  Elements.progressFill = Select("#progressFill");

  Elements.ring = Select(".ring");
  Elements.ringFg = Select("#ringFg");
  Elements.ringPct = Select("#ringPct");
  Elements.scoreHeadline = Select("#scoreHeadline");
  Elements.scoreSub = Select("#scoreSub");
  Elements.statRow = Select("#statRow");
  Elements.levelNote = Select("#levelNote");
  Elements.corrections = Select("#corrections");

  Elements.modal = Select("#modal");
  Elements.modalTitle = Select("#modalTitle");
  Elements.modalBody = Select("#modalBody");

  // The language picker holds every selectable test language.
  Elements.language.replaceChildren(...Language_Options("en"));
  // The interface picker offers every language too (native name + English name).
  Elements.userInterfaceLanguage.replaceChildren(...Language_Options("en"));

  // provider
  Select_All("#providerChips .chip").forEach((Choice) =>
    Choice.addEventListener("click", () => Select_Provider(Choice.dataset.value))
  );

  // Application programming interface key
  Select("#toggleKey").addEventListener("click", () => {
    let Show = Elements.applicationProgrammingInterfaceKey.type === "password";
    Elements.applicationProgrammingInterfaceKey.type = Show ? "text" : "password";
    Select("#toggleKey").setAttribute("aria-label", Show ? Translate("Toggle_Key.Hide") : Translate("Toggle_Key.Show"));
  });
  Elements.applicationProgrammingInterfaceKey.addEventListener("change", Persist);
  Elements.baseUniformResourceLocator.addEventListener("change", Persist);
  Elements.model.addEventListener("change", Persist);

  // number of questions
  Select_All(".stepper-btn").forEach((Button) =>
    Button.addEventListener("click", () => {
      Elements.count.value = Clamp_Integer(
        Number(Elements.count.value) + Number(Button.dataset.step),
        1,
        100,
        20
      );
      if (!State.minutesTouched) Elements.minutes.value = Elements.count.value;
    })
  );
  Select_All("#countPresets .chip").forEach((Choice) =>
    Choice.addEventListener("click", () => {
      Elements.count.value = Choice.dataset.count;
      if (!State.minutesTouched) Elements.minutes.value = Choice.dataset.count;
    })
  );
  Elements.count.addEventListener("input", () => {
    if (!State.minutesTouched) Elements.minutes.value = Clamp_Integer(Elements.count.value, 1, 180, 20);
  });

  // question style
  Select_All("#styleChips .chip").forEach((Choice) =>
    Choice.addEventListener("click", () => {
      Set_Style(Choice.dataset.value);
      Sync_Style_User_Interface();
      Persist();
    })
  );

  // categories: any number may be active
  Select_All("#categoryChips .chip").forEach((Choice) =>
    Choice.addEventListener("click", () => {
      Toggle_Category(Choice.dataset.value);
      Persist();
    })
  );

  // language & interface language
  Elements.language.addEventListener("change", Persist);
  Elements.userInterfaceLanguage.addEventListener("change", () => {
    Persist();
    Set_Language(Elements.userInterfaceLanguage.value);
  });

  // timer
  Elements.timed.addEventListener("change", () => {
    State.minutesTouched = false;
    Sync_Timed_User_Interface();
    Persist();
  });
  Elements.minutes.addEventListener("input", () => {
    State.minutesTouched = true;
  });
  Elements.passageLines.addEventListener("change", Persist);

  // notes as question source
  Elements.notesMode.addEventListener("change", () => {
    Sync_Notes_User_Interface();
    Persist();
  });
  Elements.notesText.addEventListener("input", Persist);
  Elements.loadNotesBtn.addEventListener("click", () => Elements.notesFile.click());
  Elements.notesFile.addEventListener("change", async () => {
    let File = Elements.notesFile.files && Elements.notesFile.files[0];
    if (!File) return;
    try {
      let Text = await File.text();
      Elements.notesText.value = Text;
      Elements.notesFileInfo.textContent = Translate("Notes.Size", {
        name: File.name,
        size: Math.max(1, Math.round(File.size / 1024)).toLocaleString(),
      });
      Persist();
    } catch {
      Elements.notesFileInfo.textContent = Translate("Notes.Read_Error");
    }
  });

  // actions
  Elements.genCountLabel = Select(".gen-count [data-i18n='Questions']");
  Elements.startBtn.addEventListener("click", Start_Test);
  Elements.cancelBtn.addEventListener("click", () => {
    Cancel_Generation();
    Elements.cancelBtn.disabled = true;
    Elements.genStatus.textContent = Translate("Cancelling");
  });

  Select("#submitBtn").addEventListener("click", () => Submit_Test(false));
  Select("#submitBtn2").addEventListener("click", () => Submit_Test(false));
  Select("#quitBtn").addEventListener("click", () =>
    Open_Modal(Translate("Modal.Quit.Title"), Create_Element("p", {}, Translate("Quit.Body")), [
      { label: Translate("Quit.Resume"), class: "ghost" },
      {
        label: Translate("Quit.Quit"),
        class: "primary",
        onClick: () => {
          Stop_Timer();
          State.questions = [];
          State.answers = [];
          Set_View("setup");
        },
      },
    ])
  );

  Select("#newTestBtn").addEventListener("click", () => Set_View("setup"));
  Select("#reviewBtn").addEventListener("click", () => {
    let Result_Value = State.result;
    State.filter = Result_Value && Result_Value.wrong > 0 ? "wrong" : "all";
    Render_Results();
    Elements.corrections.scrollIntoView({ behavior: "smooth", block: "start" });
  });
  Select_All("#filters .filter").forEach((Button) =>
    Button.addEventListener("click", () => {
      State.filter = Button.dataset.filter;
      Render_Results();
    })
  );

  // ribbon
  Select_All('.ribbon-btn[data-nav="setup"]').forEach((Button) =>
    Button.addEventListener("click", () => {
      if (State.view === "quiz" && State.questions.length) {
        Select("#quitBtn").click();
      } else {
        Set_View("setup");
      }
    })
  );
  Select("#btnShortcuts").addEventListener("click", () =>
    Open_Modal(Translate("Modal.Shortcuts.Title"), Shortcuts_Content())
  );
  Select("#btnAbout").addEventListener("click", () => Open_Modal(Translate("Modal.About.Title"), About_Content()));
  Select("#modalClose").addEventListener("click", Close_Modal);
  Elements.modal.addEventListener("click", (Event) => {
    if (Event.target === Elements.modal) Close_Modal();
  });

  // external links open in the system browser, never in the webview
  document.addEventListener("click", (Event) => {
    let Target_Element = Event.target as Element;
    let Entry = Target_Element.closest ? Target_Element.closest("a[href]") : null;
    if (!Entry) return;
    let Hypertext_Reference = Entry.getAttribute("href");
    if (/^https?:/i.test(Hypertext_Reference)) {
      Event.preventDefault();
      Open_External(Hypertext_Reference);
    }
  });

  document.addEventListener("keydown", On_Key_Down);
}

async function Initialize() {
  try {
    await Load_Locales();
  } catch (Error) {
    // Keep the form usable (provider, model, languages, saved key) if a translation file is unavailable.
    console.error("Could not load the interface translations.", Error);
  }
  Bind();
  let Saved = await Load_Settings();
  State.settings = Saved;
  Set_Language(Interface_Language_Codes.includes(Saved.userInterfaceLanguage) ? Saved.userInterfaceLanguage : "en", { emit: false });
  document.documentElement.lang = Current_Language;
  Write_Form(Saved);

  if (!Is_Tauri_Application) {
    let Footer = Select(".foot");
    if (Footer) Footer.textContent = Translate("Footer.Demonstration_Mode");
  }
  Set_View("setup");
}

document.addEventListener("i18n:change", Refresh_Dynamic);
Initialize();