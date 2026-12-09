// Functional interface tests (simulated mode, no Tauri) - run inside jsdom.
import { JSDOM } from "jsdom";
import { readFileSync, readdirSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import { load as Load_YAML } from "js-yaml";

let Source_Directory = fileURLToPath(new URL("./", import.meta.url));
let Failures = 0;
let Assert = (Condition, Message) => {
  if (Condition) console.log(`  ok   ${Message}`);
  else {
    console.error(`  FAIL ${Message}`);
    Failures++;
  }
};
let Sleep = (Milliseconds) => new Promise((Result_Value) => setTimeout(Result_Value, Milliseconds));
async function Wait_For(Predicate, Timeout = 20000, Label = "") {
  let Started_At = Date.now();
  while (Date.now() - Started_At < Timeout) {
    if (Predicate()) return true;
    await Sleep(40);
  }
  throw new Error(`timeout: ${Label}`);
}

// ── 0. demonstration bank sanity ────────────────────────────────────
console.log("\n0. demonstration question bank");
let { Demonstration_Questions } = await import(
  pathToFileURL(`${Source_Directory}/Demonstration Questions.ts`).href
);
Assert(Demonstration_Questions.length >= 10, `${Demonstration_Questions.length} demonstration questions`);
Assert(
  Demonstration_Questions.every((Question) => Question.options.length === 4 && new Set(Question.options).size === 4),
  "always 4 distinct options"
);
Assert(
  Demonstration_Questions.every((Question) => Number.isInteger(Question.correctIndex) && Question.correctIndex >= 0 && Question.correctIndex < 4),
  "correctIndex always in [0..3]"
);
Assert(
  Demonstration_Questions.every((Question) => Question.explanation && Question.explanation.length > 20),
  "every question has an explanation"
);
Assert(
  Demonstration_Questions.every((Question) => ["grammar","vocabulary","conjugation","comprehension","culture"].includes(Question.category)),
  "categories use the canonical ids"
);


// jsdom has no fetch, so the YAML dictionaries are read from disk.
let Locale_Directory = `${Source_Directory}/Locales/`;
globalThis.fetch = (async (Uniform_Resource_Locator: string) => {
  let File_Name = String(Uniform_Resource_Locator).split("/").pop();
  try {
    let Text = readFileSync(`${Locale_Directory}${File_Name}`, "utf8");
    return { ok: true, status: 200, text: async () => Text };
  } catch {
    return { ok: false, status: 404, text: async () => "" };
  }
}) as unknown as typeof fetch;
Assert(readdirSync(Locale_Directory).length === 38, "38 locale files shipped");

// ── jsdom environment ────────────────────────────────────────────────
let Document_Object_Model = await JSDOM.fromFile(`${Source_Directory}/index.html`, {
  url: "http://localhost/",
  runScripts: "outside-only",
  pretendToBeVisual: true,
});
let { window: Browser_Window } = Document_Object_Model;
for (let Key_Entry of ["window","document","localStorage","HTMLElement","Element","Node","KeyboardEvent","MouseEvent","CustomEvent","Option","getComputedStyle"]) {
  try {
    globalThis[Key_Entry] = Browser_Window[Key_Entry] ?? globalThis[Key_Entry];
  } catch {
    /* read-only: ignored */
  }
}
if (!Browser_Window.HTMLElement.prototype.scrollIntoView) {
  Browser_Window.HTMLElement.prototype.scrollIntoView = function () {};
}
let Select = (Selector) => document.querySelector(Selector);
let Select_All = (Selector) => [...document.querySelectorAll(Selector)];
let Press_Key = (Key_Entry) => document.dispatchEvent(new Browser_Window.KeyboardEvent("keydown", { key: Key_Entry, bubbles: true }));

// ── 1. startup ───────────────────────────────────────────────────────
console.log("\n1. initialisation");
await import(pathToFileURL(`${Source_Directory}/Application.ts`).href);
await Wait_For(() => Select("#language").options.length > 0, 10000, "language list");
Assert(!Select("#view-setup").hidden, "the setup screen is shown");
Assert(Select("#applicationProgrammingInterfaceKey").type === "password", "the application programming interface key is masked by default");
Assert(Select_All("#categoryChips .chip").length === 5, "5 category chips present");
Assert(
  Select_All("#categoryChips .chip").every((Choice) => Choice.classList.contains("active")),
  "every category is selected by default"
);
Assert(
  !Select_All("#categoryChips .chip").some((Choice) => Choice.dataset.value === "mixed"),
  "there is no Mixed option"
);
Assert(Select_All("#countPresets .chip").length === 4, "4 count presets present");
Assert(Select_All("#providerChips .chip").length === 4, "4 provider chips present");
Assert(Select("#language").options.length >= 30, `${Select("#language").options.length} test languages proposed`);
Assert(Select("#language").value === "en", "default test language is English");

// The interface starts in English (everything ships in English)…
Assert(Select("#userInterfaceLanguage").value === "en", "the interface starts in English");
Assert(Select(".hero h1").textContent.includes("Practice languages"), "the hero heading is in English");
Assert(Select("#startBtn .btn-label").textContent === "Generate the test", "the main button is in English");

// Every test language is also available as an interface language.
Assert(Select("#userInterfaceLanguage").options.length === 38, "all 38 test languages are offered as interface languages");
Assert(Select_All("#userInterfaceLanguage option").every((o) => o.value !== ""), "no empty interface-language option");

// Switch to French so the rest of this French-UI suite stays stable.
Select("#userInterfaceLanguage").value = "fr";
Select("#userInterfaceLanguage").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));
await Sleep(30);
Assert(Select("#userInterfaceLanguage").value === "fr", "the interface switch is applied");
Assert(Select(".hero h1").textContent.includes("Entraînez"), "the hero heading switches to French");
Assert(Select("#startBtn .btn-label").textContent === "Générer le test", "the main button switches to French");

// ── 2. form ──────────────────────────────────────────────────────────
console.log("\n2. formulaire");
Select("#toggleKey").click();
Assert(Select("#applicationProgrammingInterfaceKey").type === "text", "the eye button reveals the key");
Select("#toggleKey").click();

let Grammar_Chip = Select_All("#categoryChips .chip").find((Choice) => Choice.dataset.value === "grammar");
let Vocabulary_Chip = Select_All("#categoryChips .chip").find((Choice) => Choice.dataset.value === "vocabulary");
Grammar_Chip.click();
Assert(!Grammar_Chip.classList.contains("active"), "a category can be removed");
Assert(Vocabulary_Chip.classList.contains("active"), "the other categories stay active");

// Only one category left: it cannot be removed, and a second one can be added back.
for (let Value of ["conjugation", "comprehension", "culture"]) {
  Select_All("#categoryChips .chip").find((Choice) => Choice.dataset.value === Value).click();
}
Assert(
  Select_All("#categoryChips .chip.active").length === 1 &&
    Vocabulary_Chip.classList.contains("active"),
  "one category is left"
);
Vocabulary_Chip.click();
Assert(Vocabulary_Chip.classList.contains("active"), "the last category cannot be removed");
Grammar_Chip.click();
Assert(
  Select_All("#categoryChips .chip.active").length === 2,
  "two categories can be active at once"
);

Select_All("#countPresets .chip").find((Choice) => Choice.dataset.count === "20").click();
Assert(Select("#count").value === "20", "the 20 preset updates the field");

Assert(Select("#passageLines").value === "3", "the text length defaults to 3 lines");
Assert(Select("#passageLines").max === "100", "the text length is capped at 100 lines");
Select("#passageLines").value = "5";
Select("#passageLines").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));
Assert(
  JSON.parse(localStorage.getItem("lingua-settings")).passageLines === 5,
  "the text length is persisted"
);

Select("#timed").checked = true;
Select("#timed").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));
Assert(!Select("#minutesRow").hidden, "time limit shows the duration field");
Select_All("#countPresets .chip").find((Choice) => Choice.dataset.count === "10").click();
Assert(Select("#minutes").value === "10", "duration follows the question count (10)");
Select("#timed").checked = false;
Select("#timed").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));
Assert(Select("#minutesRow").hidden, "duration hides when the limit is off");

// ── 3. generation + cancellation ─────────────────────────────────────
console.log("\n3. generation (simulated mode) and cancellation");
Select("#applicationProgrammingInterfaceKey").value = "";
Select("#startBtn").click();
await Wait_For(() => !Select("#view-generating").hidden, 3000, "generation screen");
Assert(!Select("#view-generating").hidden, "simulated mode generates without a key");
Select("#cancelBtn").click();
await Wait_For(() => !Select("#view-setup").hidden, 4000, "cancellation");
Assert(!Select("#view-setup").hidden, "Cancel returns to the configuration");
Assert(Select("#applicationProgrammingInterfaceKey").value === "", "the configuration is restored after cancellation");

Select("#applicationProgrammingInterfaceKey").value = "test-key";
Select("#count").value = "6";
Select("#count").dispatchEvent(new Browser_Window.Event("input", { bubbles: true }));
Select("#startBtn").click();
await Wait_For(() => !Select("#view-generating").hidden, 3000, "generation screen (2)");
Assert(Select("#genTotal").textContent === "6", "announced total is 6");
await Wait_For(() => !Select("#view-quiz").hidden, 30000, "test start");
Assert(!Select("#view-quiz").hidden, "the test starts after generation");

// ── 4. test ──────────────────────────────────────────────────────────
console.log("\n4. test");
let Total = Select_All(".nav-cell").length;
Assert(Total === 6, `6 questions rendered (${Total})`);
Assert(Select_All(".option").length === 4, "4 options displayed");
Assert(Select(".q-title").textContent.trim().length > 0, "the stem is not empty");
Assert(Select("#pillTimer").textContent.trim().length === 5, "timer initialised (mm:ss)");

Press_Key("b");
Assert(Select_All(".option")[1].classList.contains("selected"), "the « b » key selects option B");
Press_Key("4");
Assert(Select_All(".option")[3].classList.contains("selected"), "the « 4 » key selects option D");

for (let Index = 0; Index < Total; Index++) {
  let Options = Select_All(".option");
  Options[(Index + 1) % 4].click();
  if (Index % 2 === 0) Press_Key("ArrowRight");
  else Select_All(".q-footer .btn").find((Button) => /Suivant|Terminer/.test(Button.textContent)).click();
}
Assert(Select("#pillProgress").textContent === `${Total} / ${Total}`, "reached the last question");
Assert(Select("#sideStats").textContent.includes(`Répondues : ${Total} / ${Total}`), "all questions answered");
Assert(Select("#progressFill").style.width === "100%", "progress bar at 100 %");

Select("#submitBtn").click();
await Wait_For(() => !Select("#view-results").hidden, 5000, "results screen");

// ── 5. results ───────────────────────────────────────────────────────
console.log("\n5. résultats");
Assert(!Select("#view-results").hidden, "the results screen is shown");
Assert(/^\d+%$/.test(Select("#ringPct").textContent), `ring score (${Select("#ringPct").textContent})`);
Assert(Select_All(".corr").length === Total, `${Total} corrections rendered`);
Assert(Select_All("#statRow .stat").length === 3, "3 statistics rendered");
Assert(Select("#levelNote").textContent.includes("Niveau estimé"), "estimated level shown");
Assert(Select(".corr .callout.type-note") !== null, "explanation present in the correction");

// Each correction flags the right option; on a mistake the two answers differ.
let Inverse_Value = true;
let Skipped_Inverse = true;
let okCards = 0;
let Incorrect_Cards = 0;
for (let Card of Select_All(".corr")) {
  let Correct_Badges = Card.querySelectorAll(".corr-opt.is-correct .badge.ok");
  let mine = Card.querySelector(".badge.bad");
  if (Card.classList.contains("ok")) {
    okCards++;
    // right answer: exactly one correct option, no « Votre réponse » badge
    if (Correct_Badges.length !== 1 || mine !== null) Inverse_Value = false;
  } else if (Card.classList.contains("bad")) {
    Incorrect_Cards++;
    let Correct_Badge = Card.querySelector(".badge.ok");
    // wrong answer: both badges, on two different options
    if (!Correct_Badge || !mine || Correct_Badge.parentElement === mine.parentElement) Inverse_Value = false;
  } else if (Card.classList.contains("skip")) {
    Skipped_Inverse = Skipped_Inverse && mine === null && Card.querySelector(".corr-status.skip") !== null;
  }
}
Assert(Inverse_Value, "« Bonne réponse » / « Votre réponse » badge coherence");
Assert(Skipped_Inverse, "no « Votre réponse » badge on an unanswered question");
Assert(okCards + Incorrect_Cards === Select_All(".corr.skip").length + okCards + Incorrect_Cards, "valid correction classes");

let Count_Value = (Label) =>
  Number(Select_All("#filters .filter").find((Button) => Button.textContent.startsWith(Label)).textContent.match(/\d+/)[0]);
let Wrong_Total = Count_Value("Erreurs");
let Right_Total = Count_Value("Réussites");
Assert(Wrong_Total + Right_Total === Total, `mistakes (${Wrong_Total}) + successes (${Right_Total}) = ${Total}`);
Assert(Right_Total === okCards, `the « Réussites » filter matches the successful cards (${Right_Total} = ${okCards})`);
Assert(Wrong_Total === Incorrect_Cards + Select_All(".corr.skip").length, "the « Erreurs » filter includes the unanswered");

Select_All("#filters .filter").find((Button) => Button.dataset.filter === "wrong").click();
Assert(Select_All(".corr").length === Wrong_Total, `« Erreurs » filter → ${Wrong_Total} cards`);
Select_All("#filters .filter").find((Button) => Button.dataset.filter === "right").click();
Assert(Select_All(".corr").length === Right_Total, `« Réussites » filter → ${Right_Total} cards`);
Select_All("#filters .filter").find((Button) => Button.dataset.filter === "skipped").click();
Assert(Select_All(".corr").length === 0, "« Non répondues » filter → 0 cards (everything was answered)");
Select_All("#filters .filter").find((Button) => Button.dataset.filter === "all").click();
Assert(Select_All(".corr").length === Total, "« Toutes » filter → everything displayed");

// ── 6. modals + navigation ───────────────────────────────────────────
console.log("\n6. modales et navigation");
Select("#btnShortcuts").click();
Assert(!Select("#modal").hidden, "the keyboard-shortcuts modal opens");
Assert(Select_All(".shortcut").length === 5, "5 shortcuts listed");
Press_Key("Escape");
Assert(Select("#modal").hidden, "Escape closes the modal");

Select("#btnAbout").click();
Assert(!Select("#modal").hidden && Select("#modalTitle").textContent === "À propos", "the About modal opens");
Select("#modalClose").click();
Assert(Select("#modal").hidden, "the close button closes the modal");

Select("#newTestBtn").click();
Assert(!Select("#view-setup").hidden, "« Nouveau test » returns to the configuration");
Assert(Select("#applicationProgrammingInterfaceKey").value === "test-key", "the typed key is kept in the form");
Assert(Number(Select("#count").value) > 0, "the question count is kept");
Assert(Select_All("#categoryChips .chip.active").length === 2, "the categories stay selected");

// ── 7. confirmation before abandoning ────────────────────────────────
console.log("\n7. abandon with unanswered questions");
Select("#startBtn").click();
await Wait_For(() => !Select("#view-quiz").hidden, 30000, "second test");
let Second_Total = Select_All(".nav-cell").length;
Select_All(".option")[0].click();
Select("#submitBtn2").click();
await Sleep(60);
Assert(!Select("#modal").hidden, "abandon with missing answers → confirmation");
Assert(Select("#modalTitle").textContent === "Test non terminé", "confirmation title");
Select_All("#modalBody .btn").find((Button) => Button.textContent.includes("Terminer quand même")).click();
await Wait_For(() => !Select("#view-results").hidden, 5000, "partial results");
Assert(
  Select_All(".corr.skip").length === Second_Total - 1,
  `the ${Second_Total - 1} unanswered questions are marked « Non répondue » (${Select_All(".corr.skip").length})`
);

// ── 8. scroll reset between two tests ────────────────────────────────
console.log("\n8. scroll back to the top between tests");
let Results_Scroll_Top = Select("#view-results .scroll");
let Setup_Scroll_Top = Select("#view-setup .scroll");
Results_Scroll_Top.scrollTop = 9999;
Setup_Scroll_Top.scrollTop = 9999;
Select("#newTestBtn").click();
Assert(Setup_Scroll_Top.scrollTop === 0, "« Nouveau test » shows the configuration from the top");
Select("#startBtn").click();
await Wait_For(() => !Select("#view-quiz").hidden, 30000, "third test");
Assert(Results_Scroll_Top.scrollTop === 9999, "the previous corrections keep their scroll during the test");
Select_All(".option")[0].click();
Select("#submitBtn2").click();
if (!Select("#modal").hidden) {
  Select_All("#modalBody .btn").find((Button) => Button.textContent.includes("Terminer quand même")).click();
}
await Wait_For(() => !Select("#view-results").hidden, 5000, "third-test results");
Assert(
  Results_Scroll_Top.scrollTop === 0,
  `the new results start at the top (scrollTop=${Results_Scroll_Top.scrollTop})`
);

// ── 9. interface switching, test languages, AI providers ─────────────
console.log("\n9. langues, interface et fournisseurs");
Select("#newTestBtn").click();

// Switching back to English must re-render the setup screen.
Select("#userInterfaceLanguage").value = "en";
Select("#userInterfaceLanguage").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));
await Sleep(30);
Assert(Select(".hero h1").textContent.includes("Practice languages"), "back to an English interface");
Assert(Select("#startBtn .btn-label").textContent === "Generate the test", "the main button is English again");
Select("#userInterfaceLanguage").value = "fr";
Select("#userInterfaceLanguage").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));
await Sleep(30);
Assert(Select(".hero h1").textContent.includes("Entraînez"), "French interface restored");

// A third language (German) applies its translation and persists userInterfaceLanguage.
Select("#userInterfaceLanguage").value = "de";
Select("#userInterfaceLanguage").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));
await Sleep(30);
Assert(Select("#startBtn .btn-label").textContent === "Test generieren", "a German interface is applied");
let Reloaded_Settings = JSON.parse(localStorage.getItem("lingua-settings"));
Assert(Reloaded_Settings.userInterfaceLanguage === "de", "the German interface choice is persisted");
Select("#userInterfaceLanguage").value = "fr";
Select("#userInterfaceLanguage").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));
await Sleep(30);
Assert(Select(".hero h1").textContent.includes("Entraînez"), "French interface restored after German");
Assert(JSON.parse(localStorage.getItem("lingua-settings")).userInterfaceLanguage === "fr", "userInterfaceLanguage is back to French");

// Question language.
Assert(Select("#language").value === "en", "the test language defaults to English");
Select("#language").value = "de";
Select("#language").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));
let Stored_Settings = JSON.parse(localStorage.getItem("lingua-settings"));
Assert(Stored_Settings.language === "de", "the test-language choice is persisted");
Assert(Stored_Settings.languageName === "German", "the English language name is persisted");

// Providers: OpenAI shows its endpoint field, its model list, requires a key…
let OpenAI_Chip = Select_All("#providerChips .chip").find((Choice) => Choice.dataset.value === "openai");
OpenAI_Chip.click();
Assert(!Select("#baseUniformResourceLocatorRow").hidden, "OpenAI shows the custom-endpoint field");
Assert(Select("#applicationProgrammingInterfaceKeyRequirement").textContent === "obligatoire", "OpenAI requires a key");
Assert(Select("#model").value === "gpt-4o-mini", "the OpenAI default model is proposed");
Assert(
  Select_All("#modelList option").some((o) => o.value === "gpt-4o-mini"),
  "the OpenAI model list is populated"
);
Select("#applicationProgrammingInterfaceKey").value = "sk-openai-test";
Select("#applicationProgrammingInterfaceKey").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));

// …Ollama is local: no key required, no key link, no residual key.
let Ollama_Chip = Select_All("#providerChips .chip").find((Choice) => Choice.dataset.value === "ollama");
Ollama_Chip.click();
Assert(Select("#applicationProgrammingInterfaceKey").value === "", "no residual key when switching to Ollama");
Assert(Select("#applicationProgrammingInterfaceKeyRequirement").textContent === "facultatif", "Ollama makes the key optional");
Assert(Select("#applicationProgrammingInterfaceKeyField").hidden, "Ollama hides the key field entirely");
Assert(Select("#getKeyLink").hidden, "the « get a key » link is hidden for Ollama");
Assert(Select("#model").value === "llama3.2", "the Ollama default model is proposed");

// …Gemini keeps its single-field setup (no endpoint).
let Gemini_Chip = Select_All("#providerChips .chip").find((Choice) => Choice.dataset.value === "gemini");
Gemini_Chip.click();
Assert(!Select("#applicationProgrammingInterfaceKeyField").hidden, "Gemini shows the key field");
Assert(Select("#baseUniformResourceLocatorRow").hidden, "Gemini does not show an endpoint field");
Assert(Select("#model").value === "gemini-3.5-flash-lite", "the Gemini default model is restored");

// Keys are stored per provider and restored when switching back.
Select_All("#providerChips .chip").find((Choice) => Choice.dataset.value === "openai").click();
Assert(Select("#applicationProgrammingInterfaceKey").value === "sk-openai-test", "the OpenAI key typed earlier is restored");

Stored_Settings = JSON.parse(localStorage.getItem("lingua-settings"));
Assert(Stored_Settings.keys.openai === "sk-openai-test", "the OpenAI key is persisted in its own slot");
Assert(Stored_Settings.provider === "openai", "the selected provider is persisted");
Assert(Stored_Settings.models.openai === "gpt-4o-mini", "the provider model is persisted");

// ── 10. notes: source (Classic) and style references (Exercises) ─────
console.log("\n10. notes : source et références de style");
Assert(Select("#notesBlock").hidden, "the notes area is hidden by default");
Assert(Select_All("#styleChips .chip").length === 2, "2 question styles proposed");
Assert(
  Select_All("#styleChips .chip.active").length === 1 &&
    Select_All("#styleChips .chip.active")[0].dataset.value === "exercises",
  "Exercises style is the default"
);
Assert(
  Select_All("#categoryChips .chip").every((Choice) => !Choice.disabled),
  "the category chips are enabled by default"
);

Select("#notesMode").checked = true;
Select("#notesMode").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));
await Sleep(20);
Assert(!Select("#notesBlock").hidden, "enabling the notes switch shows the textarea");
Assert(
  Select_All("#categoryChips .chip").every((Choice) => !Choice.disabled),
  "the category chips stay enabled in notes mode"
);
Assert(Select("#notesCatNote").hidden, "the ignored-category notice is hidden");
Assert(
  !Select("#notesStyleNote").hidden,
  "Exercises style explains the notes are style references"
);

Select("#notesText").value = "avoir l'air = to seem\nfaire la grasse matinée = to sleep in";
Select("#notesText").dispatchEvent(new Browser_Window.Event("input", { bubbles: true }));
await Sleep(20);
Stored_Settings = JSON.parse(localStorage.getItem("lingua-settings"));
Assert(Stored_Settings.useNotes === true, "the notes mode is persisted");
Assert(Stored_Settings.notes.includes("grasse matinée"), "the notes text is persisted");

// The category filter still applies with notes on.
Stored_Settings = JSON.parse(localStorage.getItem("lingua-settings"));
Assert(
  Array.isArray(Stored_Settings.categories) &&
    Stored_Settings.categories.includes("vocabulary") &&
    Stored_Settings.categories.includes("grammar"),
  "notes mode keeps the chosen categories"
);

// Notes are unlimited: nothing is truncated.
Select("#notesText").value = "x".repeat(90000) + "fin";
Select("#notesText").dispatchEvent(new Browser_Window.Event("input", { bubbles: true }));
Stored_Settings = JSON.parse(localStorage.getItem("lingua-settings"));
Assert(
  Stored_Settings.notes.length === 90003 && Stored_Settings.notes.endsWith("fin"),
  `the notes are kept in full (${Stored_Settings.notes.length} chars)`
);
Assert(Stored_Settings.style === "exercises", "the Exercises style is persisted");

// Loading a file fills the textarea and shows the file name.
let Demonstration_File = new Browser_Window.File(["ignore"], "vocab.txt", { type: "text/plain" });
Demonstration_File.text = () => Promise.resolve("pomme = apple\nchat = cat");
Object.defineProperty(Select("#notesFile"), "files", {
  value: { 0: Demonstration_File, length: 1 },
  configurable: true,
});
Select("#notesFile").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));
await Wait_For(
  () => Select("#notesText").value.includes("pomme = apple"),
  3000,
  "the file content is pasted into the notes"
);
Assert(Select("#notesFileInfo").textContent.includes("vocab.txt"), "the file name is displayed");

// In Classic style, notes are the source: an empty notes file is rejected.
Select_All("#styleChips .chip").find((Choice) => Choice.dataset.value === "classic").click();
await Sleep(20);
Stored_Settings = JSON.parse(localStorage.getItem("lingua-settings"));
Assert(Stored_Settings.style === "classic", "the Classic style is persisted");
Assert(Select("#notesStyleNote").hidden, "the style-reference note is hidden in Classic style");
Select("#notesText").value = "";
Select("#notesText").dispatchEvent(new Browser_Window.Event("input", { bubbles: true }));
Select("#startBtn").click();
await Sleep(20);
Assert(!Select("#setupError").hidden, "an empty notes file shows an error in Classic style");
Assert(
  Select("#setupError").textContent.includes("Collez vos notes"),
  "the empty-notes error is in French"
);
Assert(Select("#view-setup").hidden === false, "no generation starts without notes");

// Back to Exercises: notes are style references and simulated generation works.
Select_All("#styleChips .chip").find((Choice) => Choice.dataset.value === "exercises").click();
await Sleep(20);
Assert(!Select("#notesStyleNote").hidden, "the style-reference note is shown again");
Select("#notesText").value = "bonjour = hello\nmerci = thank you";
Select("#notesText").dispatchEvent(new Browser_Window.Event("input", { bubbles: true }));
Select("#startBtn").click();
await Wait_For(() => !Select("#view-quiz").hidden, 30000, "notes-based test");
Select_All(".option")[0].click();
Select("#submitBtn2").click();
if (!Select("#modal").hidden) {
  Select_All("#modalBody .btn").find((Button) => Button.textContent.includes("Terminer quand même")).click();
}
await Wait_For(() => !Select("#view-results").hidden, 5000, "notes-based results");

// Turning notes mode off restores the category chips.
Select("#newTestBtn").click();
Select("#notesMode").checked = false;
Select("#notesMode").dispatchEvent(new Browser_Window.Event("change", { bubbles: true }));
await Sleep(20);
Assert(Select("#notesBlock").hidden, "the notes area hides again");
Assert(
  Select_All("#categoryChips .chip").every((Choice) => !Choice.disabled),
  "the category chips are re-enabled when notes mode is off"
);

// ── 11. translations ────────────────────────────────────────────────
console.log("\n11. locales");
let English_Dictionary = Load_YAML(
  readFileSync(`${Locale_Directory}English.yaml`, "utf8")
) as Record<string, string>;
let English_Keys = Object.keys(English_Dictionary).sort().join("|");
for (let File_Name of readdirSync(Locale_Directory).sort()) {
  let Dictionary = Load_YAML(readFileSync(`${Locale_Directory}${File_Name}`, "utf8")) as Record<string, string>;
  Assert(
    Object.keys(Dictionary).sort().join("|") === English_Keys,
    `${File_Name} has every key`
  );
  Assert(
    Object.values(Dictionary).every(
      (Value) => typeof Value === "string" && Value.trim().length > 0
    ),
    `${File_Name} has no empty string`
  );
}

console.log(Failures === 0 ? "\n✅ ALL TESTS PASS" : `\n❌ ${Failures} failure(s)`);
process.exit(Failures === 0 ? 0 : 1);