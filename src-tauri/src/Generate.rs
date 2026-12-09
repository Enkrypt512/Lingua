//! Test generation: prompts, schema, parallel batches and validation.

use crate::Providers::{Adapter, Provider_Cfg, Timeout};
use futures::stream::{self, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use tauri::Emitter;

const Batch: usize = 8;
const Top_Up_Rounds: usize = 2;

/// Exercise style samples a few reference items so models cannot re-emit the whole bank.
const Reference_Items: usize = 3;
const Reference_Max_Chars: usize = 4_000;
/// Length of the word runs used to detect an item copied from the reference bank.
const Copy_Shingle: usize = 6;
const Cancelled: &str = "CANCELLED";
const Event: &str = "generation-progress";

/// Every selectable question category, in display order.
const Category_Identifiers: [&str; 5] = [
    "grammar",
    "vocabulary",
    "conjugation",
    "comprehension",
    "culture",
];

// ───────────────────────────── inputs / outputs ─────────────────────────────

/// What the frontend sends to start a generation.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Generate_Request {
    pub count: u32,
    /// Question categories the test may use; an empty list means every category.
    #[serde(default)]
    pub categories: Vec<String>,
    pub level: String,
    /// Test language code, e.g. `en`, `fr`, `de` (see `src/Languages.ts`).
    #[serde(default)]
    pub language: String,
    /// English name of the test language, e.g. `English`.
    #[serde(default)]
    pub language_name: String,
    /// When true the questions must be derived from `notes` and the category is ignored.
    #[serde(default)]
    pub use_notes: bool,
    /// Item style: `exercises` for fresh document-based items, `classic` for the generic bank.
    #[serde(default)]
    pub style: String,
    /// Student notes used as source (Classic) or as a small style sample (Exercises).
    #[serde(default)]
    pub notes: String,
    /// Passage length in lines (1-100, default 3); standalone items ignore it.
    #[serde(default = "Default_Passage_Lines")]
    pub passage_lines: u32,
    pub provider: Provider_Cfg,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub id: u32,
    pub category: String,
    pub level: String,
    pub passage: Option<String>,
    pub text: String,
    pub options: Vec<String>,
    pub correct_index: usize,
    pub explanation: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    done: u32,
    total: u32,
    phase: String,
}

/// Shape expected from the model.
#[derive(Deserialize)]
struct Raw_Batch {
    #[serde(default)]
    questions: Vec<Raw_Question>,
}

#[derive(Deserialize)]
struct Raw_Question {
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    level: Option<String>,
    #[serde(default)]
    passage: Option<String>,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    options: Vec<String>,
    #[serde(default)]
    correct_index: Option<usize>,
    #[serde(default)]
    explanation: Option<String>,
}

// ───────────────────────────── system prompt ─────────────────────────────

const System: &str = r#"You are a professional item writer for standardized language tests (DELE, Goethe-Zertifikat, Cambridge, JLPT, HSK…), from level A1 to C2 of the CEFR. You write multiple-choice questions of the quality found in official test banks and in published exercise books.

HARD RULES:
1. The test language is specified in the request. Write EVERYTHING in that language: stem, options, passage and explanation, natural, idiomatic, error-free, with no translation artefacts.
2. Each question offers exactly 4 options. Exactly one is correct.
3. `correct_index` (0 to 3) is chosen genuinely at random: the position of the correct answer must vary from question to question. NEVER always place the correct answer first.
4. The 3 distractors are plausible: same register of language, roughly the same length, grammatically correct. Forbidden: "all of the answers above", absurd answers, duplicates.
5. Each question tests a different idea, rule or fact from the other questions in the batch.
6. `explanation`: 1 to 3 sentences that say why the correct answer is right and how the distractors are wrong (pedagogical tone, like a teacher's answer key).
7. `passage`: a reading text ONLY when the question depends on it; otherwise an empty string. Follow the passage length given in the request, counted at roughly 12 words per printed line: a long request needs several developed paragraphs, never a single short paragraph.
8. `category` is one of the fixed identifiers: grammar, vocabulary, conjugation, comprehension, culture.
9. `level` is one of A1, A2, B1, B2, C1, C2: your honest CEFR estimate of the question.
10. No political, sensitive or discriminatory content. No trick questions unrelated to language proficiency.

Answer ONLY with a single JSON object of the form {"questions": [...]} matching the requested schema."#;

// ───────────────────────────── output schema ─────────────────────────────

fn Default_Passage_Lines() -> u32 {
    3
}

/// Approximate number of words for a passage of `lines` printed lines.
fn Passage_Words(lines: u32) -> u32 {
    lines.saturating_mul(12)
}

/// True when a passage is far below the requested line count, at 6 words per line.
fn Passage_Too_Short(q: &Question, lines: u32) -> bool {
    match &q.passage {
        Some(passage) => Tokens(passage).len() < (lines as usize * 6).max(20),
        None => false,
    }
}

fn Schema(strict: bool) -> Value {
    if strict {
        json!({
            "type": "object",
            "properties": {
                "questions": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "category": { "type": "string", "enum": ["grammar","vocabulary","conjugation","comprehension","culture"] },
                            "level": { "type": "string", "enum": ["A1","A2","B1","B2","C1","C2"] },
                            "passage": { "type": "string", "description": "Reading text for comprehension questions, otherwise an empty string" },
                            "text": { "type": "string" },
                            "options": { "type": "array", "items": { "type": "string" } },
                            "correct_index": { "type": "integer", "minimum": 0, "maximum": 3 },
                            "explanation": { "type": "string" }
                        },
                        "required": ["category","level","passage","text","options","correct_index","explanation"],
                        "additionalProperties": false
                    }
                }
            },
            "required": ["questions"],
            "additionalProperties": false
        })
    } else {
        // Loose variant, used as a fallback when the application programming interface rejects the strict schema.
        json!({
            "type": "object",
            "properties": {
                "questions": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "category": { "type": "string" },
                            "level": { "type": "string" },
                            "passage": { "type": "string" },
                            "text": { "type": "string" },
                            "options": { "type": "array", "items": { "type": "string" } },
                            "correct_index": { "type": "integer" },
                            "explanation": { "type": "string" }
                        },
                        "required": ["category","level","text","options","correct_index","explanation"]
                    }
                }
            },
            "required": ["questions"]
        })
    }
}

// ───────────────────────────── generation ─────────────────────────────

pub async fn Generate(
    app: &tauri::AppHandle,
    cancel: &AtomicBool,
    Req: Generate_Request,
) -> Result<Vec<Question>, String> {
    let count = Req.count.clamp(1, 100) as usize;

    let adapter = Adapter::new(Req.provider.clone())?;
    if adapter.needs_key()
        && Req
            .provider
            .application_programming_interface_key
            .trim()
            .is_empty()
    {
        return Err("Application programming interface key missing. Add your application programming interface key in the settings.".into());
    }
    if adapter.model().is_empty() {
        return Err("No model selected. Pick a model in the settings.".into());
    }

    let client = reqwest::Client::builder()
        .timeout(Timeout)
        .user_agent("lingua/0.1")
        .build()
        .map_err(|e| format!("Could not create the HTTP client: {e}"))?;

    let done = AtomicU32::new(0);
    let mut collected: Vec<Question> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    // Split into batches.
    let mut sizes: Vec<usize> = Vec::new();
    let mut left = count;
    while left > 0 {
        let n = left.min(Batch);
        sizes.push(n);
        left -= n;
    }

    // ── Phase 1: first batch alone (it feeds the list of stems to avoid)
    let first = sizes.remove(0);
    let batch = Run_Batch(app, cancel, &client, &Req, first, &[], &done).await?;
    for q in batch {
        if seen.insert(Key(&q.text)) {
            collected.push(q);
        }
    }

    // ── Phase 2: remaining batches, 2 in parallel, avoiding the stems of batch 1
    if !sizes.is_empty() {
        let stems: Vec<String> = collected.iter().map(|q| q.text.clone()).collect();
        // Explicit references are `Copy`, so each future can capture them without moving.
        let (r_req, r_client, r_done, r_cancel) = (&Req, &client, &done, cancel);
        let results: Vec<Result<Vec<Question>, String>> = stream::iter(sizes)
            .map(|n| {
                let app = app.clone();
                let stems = stems.clone();
                async move { Run_Batch(&app, r_cancel, r_client, r_req, n, &stems, r_done).await }
            })
            .buffered(2)
            .collect()
            .await;

        for res in results {
            match res {
                Ok(batch) => {
                    for q in batch {
                        if seen.insert(Key(&q.text)) {
                            collected.push(q);
                        }
                    }
                }
                Err(e) => {
                    // Stop right away: in-flight batches must not keep burning quota.
                    cancel.store(true, Ordering::SeqCst);
                    return Err(e);
                }
            }
        }
    }

    // ── Phase 3: top up when the model produced too few questions
    let mut rounds = 0;
    while collected.len() < count && rounds < Top_Up_Rounds {
        if cancel.load(Ordering::SeqCst) {
            return Err(Cancelled.to_string());
        }
        let need = count - collected.len();
        let stems: Vec<String> = collected.iter().map(|q| q.text.clone()).collect();
        match Run_Batch(app, cancel, &client, &Req, need.min(Batch), &stems, &done).await {
            Ok(batch) => {
                for q in batch {
                    if seen.insert(Key(&q.text)) {
                        collected.push(q);
                    }
                }
            }
            Err(e) if e == Cancelled => return Err(e),
            // On top-up we keep what we have rather than failing the whole test.
            Err(_) => break,
        }
        rounds += 1;
    }

    if collected.is_empty() {
        return Err(
            "No question could be generated. Check your application programming interface key, model and connection.".into(),
        );
    }

    // Shuffled order: questions do not arrive grouped by batch.
    let mut rng = Rng::new();
    Shuffle(&mut collected, &mut rng);
    collected.truncate(count);
    for (i, q) in collected.iter_mut().enumerate() {
        q.id = i as u32 + 1;
    }

    let _ = app.emit(
        Event,
        Progress {
            done: count as u32,
            total: count as u32,
            phase: "done".into(),
        },
    );

    Ok(collected)
}

/// Runs one batch, with a retry when the answer is unreadable. Emits progress.
async fn Run_Batch(
    app: &tauri::AppHandle,
    cancel: &AtomicBool,
    client: &reqwest::Client,
    Req: &Generate_Request,
    n: usize,
    stems: &[String],
    done: &AtomicU32,
) -> Result<Vec<Question>, String> {
    let batch = Request_Batch(cancel, client, Req, n, stems).await?;
    let done_now = batch.len() as u32;
    let total = done.fetch_add(done_now, Ordering::SeqCst) + done_now;
    let _ = app.emit(
        Event,
        Progress {
            done: total,
            total: Req.count.clamp(1, 100),
            phase: "generating".into(),
        },
    );
    Ok(batch)
}

/// Runs one batch (request, validation, retries) without Tauri types, so it can be tested.
async fn Request_Batch(
    cancel: &AtomicBool,
    client: &reqwest::Client,
    Req: &Generate_Request,
    n: usize,
    stems: &[String],
) -> Result<Vec<Question>, String> {
    let adapter = Adapter::new(Req.provider.clone())?;
    if adapter.needs_key()
        && Req
            .provider
            .application_programming_interface_key
            .trim()
            .is_empty()
    {
        return Err("Application programming interface key missing. Add your application programming interface key in the settings.".into());
    }

    let mut accepted: Vec<Question> = Vec::new();
    let mut attempt = 0usize;
    let mut copy_rounds = 0usize;
    let mut loose_schema = false;

    loop {
        if cancel.load(Ordering::SeqCst) {
            return Err(Cancelled.to_string());
        }
        let want = n.saturating_sub(accepted.len());
        if want == 0 {
            break;
        }
        let size = if attempt > 0 && want > 4 {
            want / 2
        } else {
            want
        };

        // Avoid stems already produced and rotate the style sample on retries.
        let mut avoid = stems.to_vec();
        avoid.extend(accepted.iter().map(|q| q.text.clone()));
        let seed = avoid.len() + copy_rounds * 7;
        let prompt = Build_Prompt_Seeded(Req, size, &avoid, attempt > 0 || copy_rounds > 0, seed);
        let result = adapter
            .complete(
                client,
                System,
                &prompt,
                &Schema(!loose_schema),
                !loose_schema,
            )
            .await;

        match result {
            Ok(text) => match Parse_Batch(&text, Req) {
                Ok(batch) => {
                    let got = batch.len();
                    accepted.extend(batch);
                    if accepted.len() >= n {
                        break;
                    }
                    // Copies of the references are rejected and replacements requested.
                    if got == 0 && copy_rounds >= 2 {
                        break;
                    }
                    copy_rounds += 1;
                    if copy_rounds > 3 {
                        break;
                    }
                    continue;
                }
                Err(e) => {
                    if attempt < 2 {
                        attempt += 1;
                        continue;
                    }
                    return Err(e);
                }
            },
            Err(e) => {
                // The strict schema was rejected: retry once with the loose one.
                let lower = e.to_lowercase();
                if !loose_schema
                    && (e.starts_with("HTTP 400")
                        || lower.contains("schema")
                        || lower.contains("json_schema"))
                {
                    loose_schema = true;
                    continue;
                }
                return Err(e);
            }
        }
    }

    accepted.truncate(n);
    Ok(accepted)
}

// ───────────────────────────── prompt ─────────────────────────────

/// Name of the test language, as sent by the frontend (falls back to the code).
fn Language_Of(Req: &Generate_Request) -> String {
    let name = Req.language_name.trim();
    if !name.is_empty() {
        return name.to_string();
    }
    let code = Req.language.trim();
    if code.is_empty() {
        return "the test language".to_string();
    }
    code.to_uppercase()
}

#[cfg(test)]
fn Build_Prompt(Req: &Generate_Request, n: usize, stems: &[String], retry: bool) -> String {
    Build_Prompt_Seeded(Req, n, stems, retry, 0)
}

/// Rotates the sampled reference items so a retry does not reuse copied examples.
fn Build_Prompt_Seeded(
    Req: &Generate_Request,
    n: usize,
    stems: &[String],
    retry: bool,
    seed: usize,
) -> String {
    let lang = Language_Of(Req);
    let selected = Selected_Categories(Req);
    let category_label = Categories_Label(&selected, &lang);
    let category_heading = if selected.len() == 1 {
        "Category"
    } else {
        "Categories"
    };
    let mut p = String::new();
    p.push_str(&format!(
        "Write exactly {n} multiple-choice questions (4 options, exactly one correct) in {lang}.\n\
         Write every field in {lang}: text, options, passage and explanation.\n\n"
    ));
    if Is_Exercises(Req) {
        p.push_str(&Exercises_Block(Req, n));
        if Req.use_notes && !Req.notes.trim().is_empty() {
            p.push_str(
                "\nSTYLE REFERENCES: a few real exercise items, sampled from the student's material and\n\
                 given ONLY as a model of form and difficulty. They are not topics to reuse. Write\n\
                 entirely new items:\n\
                - never copy, translate, paraphrase or lightly rewrite a reference document, question,\n\
                   option or explanation;\n\
                - never reuse their characters, places, situations, facts, themes or answer options;\n\
                - do not simply swap a few words: invent new documents and new questions;\n\
                - no run of more than five consecutive words from a reference may appear in your output;\n\
                - the references show the shape, the tone and the level, nothing else: a\n\
                   comprehension reference has a document and a question, while a grammar,\n\
                   vocabulary or conjugation reference is a standalone gap sentence. Keep that\n\
                   difference, do not turn a standalone exercise into a new reading passage.\n\n",
            );
            p.push_str(&Reference_Sample(&Req.notes, seed));
            p.push_str("\n\n");
        }
    } else if Req.use_notes && !Req.notes.trim().is_empty() {
        p.push_str(&format!(
            "{category_heading}: {category_label}. Every question must belong to that selection,\n\
             even though the content comes from the source material below.\n\
             Level: {}.\n\n",
            Level_Label(&Req.level)
        ));
        p.push_str(
            "SOURCE MATERIAL: the student's notes (word lists, translations, lesson notes).\n\
             The questions MUST be based on this material and nothing else: test exactly the words,\n\
             phrases, rules or facts it contains. For a translation list, ask for example the meaning\n\
             of the phrase in the test language, its English equivalent, or a fill-in-the-blank sentence using it.\n\
             Spread the questions across the whole material; never invent content absent from it.\n\
             Skip any note that cannot produce the requested category, and never add an item of\n\
             another category:\n\n",
        );
        p.push_str(&Req.notes);
        p.push_str("\n\n");
        let lines = Req.passage_lines.clamp(1, 100);
        p.push_str(&format!(
            "Passage length: when a question has a `passage`, it must be about {lines} printed line{} (roughly {} words). A passage clearly shorter than that is invalid.\n",
            if lines == 1 { "" } else { "s" },
            Passage_Words(lines)
        ));
    } else {
        p.push_str(&format!("{category_heading}: {category_label}.\n"));
        p.push_str(&format!("Level: {}.\n", Level_Label(&Req.level)));
        let lines = Req.passage_lines.clamp(1, 100);
        p.push_str(&format!(
            "\nPassage length: when a question has a `passage`, it must be about {lines} printed line{} (roughly {} words). A passage clearly shorter than that is invalid.\n",
            if lines == 1 { "" } else { "s" },
            Passage_Words(lines)
        ));
    }

    if !stems.is_empty() {
        p.push_str(
            "\nSubjects already used in this test. DO NOT REPEAT them, neither the wording nor the content:\n",
        );
        for (i, s) in stems.iter().enumerate() {
            p.push_str(&format!("{}. {}\n", i + 1, Truncate(s, 100)));
        }
    }
    if retry {
        p.push_str(
            "\nIMPORTANT: your previous answer could not be used: items were rejected because\n\
             they were invalid, copied the references, were far too short for the requested\n\
             passage length, or did not follow the format of their category. Do not repeat them:\n\
             write different items that follow the item format above exactly. Answer with ONLY\n\
             the requested JSON, no text outside the JSON, no comments.\n",
        );
    }
    p
}

/// Short, varied sample of numbered note items used only as a shape reference.
fn Reference_Sample(notes: &str, seed: usize) -> String {
    let blocks = Numbered_Blocks(notes);
    if blocks.len() < 2 {
        return Clip_At_Boundary(notes, Reference_Max_Chars).to_string();
    }

    let count = Reference_Items.min(blocks.len());
    let stride = (blocks.len() / count).max(1);
    let start = seed.wrapping_mul(7) % blocks.len();
    let mut picked: Vec<usize> = Vec::with_capacity(count);
    for k in 0..count {
        let mut i = (start + k * stride) % blocks.len();
        while picked.contains(&i) {
            i = (i + 1) % blocks.len();
        }
        picked.push(i);
    }
    picked.sort_unstable();

    let per_item = (Reference_Max_Chars / count).max(500);
    let mut out = String::new();
    for (k, i) in picked.iter().enumerate() {
        out.push_str(&format!("\n--- reference {} ---\n", k + 1));
        out.push_str(Clip_At_Boundary(blocks[*i], per_item));
    }
    out
}

/// Splits notes on numbered-item lines; text before the first number stays its own block.
fn Numbered_Blocks(notes: &str) -> Vec<&str> {
    let mut starts: Vec<usize> = Vec::new();
    let mut pos = 0usize;
    for line in notes.split_inclusive('\n') {
        let t = line.trim_start();
        let digits = t.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 {
            let rest = &t[digits..];
            if rest.starts_with(". ") || rest.trim_end() == "." {
                starts.push(pos);
            }
        }
        pos += line.len();
    }
    if starts.is_empty() {
        return Vec::new();
    }
    if starts[0] > 0 {
        starts.insert(0, 0);
    }

    let mut out = Vec::with_capacity(starts.len());
    for (i, start) in starts.iter().enumerate() {
        let end = starts.get(i + 1).copied().unwrap_or(notes.len());
        if end > *start {
            out.push(&notes[*start..end]);
        }
    }
    out
}

/// Cuts `s` to at most `max` characters, preferring a line or sentence end.
fn Clip_At_Boundary(s: &str, max: usize) -> &str {
    if s.chars().count() <= max {
        return s;
    }
    let cut = s.char_indices().nth(max).map(|(i, _)| i).unwrap_or(s.len());
    let head = &s[..cut];
    let end = head
        .rfind(['\n', '.', '!', '?'])
        .map(|i| i + 1)
        .unwrap_or(head.len());
    &s[..end]
}

// ───────────────────────────── copy detection ─────────────────────────────

/// The reference bank reduced to normalised words and word-run hashes.
struct Reference_Bank {
    normalized: String,
    shingles: HashSet<u64>,
}

fn Tokens(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

fn Hash_Words(words: &[String]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for w in words {
        for b in w.as_bytes() {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100_0000_01b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

fn Shingle_Set(words: &[String], k: usize) -> HashSet<u64> {
    let mut out = HashSet::new();
    if words.len() >= k {
        for w in words.windows(k) {
            out.insert(Hash_Words(w));
        }
    }
    out
}

fn Reference_Bank(notes: &str) -> Reference_Bank {
    let words = Tokens(notes);
    let shingles = Shingle_Set(&words, Copy_Shingle);
    Reference_Bank {
        normalized: words.join(" "),
        shingles,
    }
}

/// Detects copied or lightly rewritten items via exact matches and shared word runs.
fn Copies_References(q: &Question, bank: &Reference_Bank) -> bool {
    let stem = Tokens(&q.text).join(" ");
    if stem.chars().count() >= 24 && bank.normalized.contains(&stem) {
        return true;
    }
    if let Some(passage) = &q.passage {
        let p = Tokens(passage).join(" ");
        if p.chars().count() >= 40 && bank.normalized.contains(&p) {
            return true;
        }
    }

    let body = format!("{} {}", q.passage.as_deref().unwrap_or(""), q.text);
    let words = Tokens(&body);
    if words.len() < Copy_Shingle + 1 {
        return false;
    }
    let shingles = Shingle_Set(&words, Copy_Shingle);
    if shingles.is_empty() {
        return false;
    }
    let hits = shingles
        .iter()
        .filter(|h| bank.shingles.contains(h))
        .count();
    hits * 100 >= shingles.len() * 30
}

/// True when the request asks for Exercises-style items.
fn Is_Exercises(Req: &Generate_Request) -> bool {
    Req.style.eq_ignore_ascii_case("exercises")
}

/// What one Exercises-style item of `Category` tests, as a verb phrase.
fn Category_Focus(Category: &str) -> &'static str {
    match Category {
        "grammar" => "tests ONE grammar point (agreement, an article, a pronoun, a preposition, a\n\
             connector, word order…). `text` is a single sentence from an everyday situation with\n\
             exactly one gap written `___`; the four options are the forms that could fill that gap.",
        "vocabulary" => "tests ONE word or expression. `text` is a single sentence with exactly\n\
             one gap written `___`, or a short definition prompt; the four options are words or\n\
             expressions of the same register, and only one fits the meaning or the situation.",
        "conjugation" => "tests ONE verb form. `text` is a single sentence with exactly one gap\n\
             written `___` and the infinitive in brackets, for example « Hier, elle (aller) ___ au\n\
             marché. »; the four options are conjugated forms of that verb (different persons,\n\
             tenses or moods).",
        "culture" => "tests ONE cultural fact about the countries where the test language is\n\
             spoken: a place, institution, custom, media, historical reference or current event. It\n\
             is a standalone question that can be answered without any text. The four options are\n\
             parallel statements.",
        "comprehension" => "asks what we learn from the document: what someone wants, thinks or\n\
             proposes, why they act, what the goal or result is, what changed… Do not ask for a\n\
             word-for-word detail at B1 and above. The four options are parallel statements.",
        _ => "belongs to one of the selected categories.",
    }
}

/// Brief for Exercises style: separate comprehension, grammar, vocabulary and culture items.
fn Exercises_Block(Req: &Generate_Request, n: usize) -> String {
    let lines = Req.passage_lines.clamp(1, 100);
    let selected = Selected_Categories(Req);
    let single = if selected.len() == 1 {
        Some(selected[0].as_str())
    } else {
        None
    };

    let focus = match single {
        Some(Category) => format!("The question {}", Category_Focus(Category)),
        None => {
            let rules: Vec<String> = selected
                .iter()
                .map(|Category| format!("- {Category}: {}", Category_Focus(Category)))
                .collect();
            format!(
                "Each question tests exactly one of the selected categories:\n{}",
                rules.join("\n")
            )
        }
    };

    let category_rule = if let Some(Category) = single {
        format!("always \"{Category}\" (never another category).")
    } else if selected.len() == Category_Identifiers.len() {
        let cycle = [
            "comprehension",
            "grammar",
            "vocabulary",
            "grammar",
            "conjugation",
            "vocabulary",
            "comprehension",
            "culture",
        ];
        let plan: Vec<&str> = (0..n.max(1)).map(|i| cycle[i % cycle.len()]).collect();
        format!(
            "follows this order, one per question: {}. Never use another category, and never\n\
             make every item \"comprehension\". Conjugation is the rarest kind: never more\n\
             than one item in eight, and never turn a grammar or vocabulary item into a\n\
             verb-form question.",
            plan.join(", ")
        )
    } else {
        let plan: Vec<&str> = (0..n.max(1))
            .map(|i| selected[i % selected.len()].as_str())
            .collect();
        format!(
            "follows this order, one per question: {}. Never use another category, and spread\n\
             the items as evenly as possible across the selected categories.",
            plan.join(", ")
        )
    };

    let words = Passage_Words(lines);
    let lines_plural = if lines == 1 { "" } else { "s" };
    let document_shape = format!(
        "A) COMPREHENSION ITEM (category \"comprehension\"): the only kind with a document:\n\
        - `passage` holds the transcript of an authentic-sounding audio extract: a\n\
           conversation in a shop, a station or an office; a phone call; a radio news item; an\n\
           interview extract; a voicemail; an advert; a museum or city guide; a podcast extract.\n\
           Vary the type and the situation from item to item.\n\
        - It must sound like natural spoken language from real media: everyday situations, clear\n\
           but idiomatic, no stage directions, no speaker labels, and no “Écoutez le document\n\
           sonore” boilerplate.\n\
        - Length: about {lines} printed line{lines_plural}, roughly {words} words (10-15 words\n\
           per line). This is a requirement, not a suggestion: several developed paragraphs are\n\
           needed, never a single short paragraph.\n\
        - `text` asks ONE question about that document, worded like a real exercise item.\n\
        - The four options are parallel statements; exactly one is supported by the document.\n"
    );

    let standalone_shape = "B) STANDALONE ITEM (categories \"grammar\", \"vocabulary\", \"conjugation\", \"culture\"):\n\
        - `passage`: ALWAYS an empty string. Never put a text, dialogue, article, notice or\n\
           document here, not even a short one.\n\
        - `text`: one self-contained sentence or question (at most two sentences) that can be\n\
           answered with no other context. Grammar, vocabulary and conjugation items use a single\n\
           sentence with exactly one gap written `___`.\n\
        - The four options fit that one slot and are parallel in length and register.\n\
        - Never mention a document (\"selon le document\", \"dans le texte\", \"d'après\n\
           l'extrait\"…), and never ask a reading-comprehension question: the item asks about a\n\
           form, a word or a fact, not about what a text says.";

    let shapes = match single {
        Some("comprehension") => document_shape,
        Some(_) => standalone_shape.to_string(),
        None if selected.iter().any(|Category| Category == "comprehension") => {
            format!("{document_shape}\n         {standalone_shape}")
        }
        None => standalone_shape.to_string(),
    };

    format!(
        "ITEM FORMAT: exercise-style items.\n\
         The test is a set of SEPARATE exercises of different kinds, not one reading test with\n\
         different labels. Every item must be solvable on its own, without the other items.\n\
         \n\
         {shapes}\n\
         \n\
         WHAT EACH ITEM TESTS:\n\
         {focus}\n\
         \n\
        - `category`: {category_rule}\n\
        - The category must describe what is really tested. Do not label a comprehension question\n\
           as \"grammar\" or \"vocabulary\", and do not dress a reading passage up as a grammar\n\
           exercise. A grammar item contains no document and asks about a form; a vocabulary item\n\
           asks about a word; only comprehension items have a document. A gap sentence that gives\n\
           the infinitive in brackets, or whose options are conjugated forms of one verb, is\n\
           `conjugation` even when the underlying rule concerns agreement.\n\
        - `explanation`: 1-3 sentences giving the rule or the meaning that justifies the answer\n\
           and explaining why each distractor fails.\n\
         Level: {}.\n",
        Level_Label(&Req.level)
    )
}

fn Category_Label(cat: &str, language: &str) -> String {
    match cat {
        "grammar" => "grammar only (agreement, syntax, pronouns, prepositions, articles…)"
            .to_string(),
        "vocabulary" => {
            "vocabulary only (synonyms, antonyms, register of language, idioms…)".to_string()
        }
        "conjugation" => {
            "verb conjugation only (tenses, subject-verb agreement, irregular forms…)".to_string()
        }
        "comprehension" => {
            "written comprehension only (every question is based on the text given in `passage`)"
                .to_string()
        }
        "culture" => format!(
            "general knowledge about the countries where {language} is spoken (geography, arts, history, daily life…)"
        ),
        _ => "a mix of language skills".to_string(),
    }
}

/// Short name of a category, used when several are selected.
fn Category_Name(Category: &str, language: &str) -> String {
    match Category {
        "conjugation" => "verb conjugation".to_string(),
        "comprehension" => "reading comprehension".to_string(),
        "culture" => format!("general knowledge about the countries where {language} is spoken"),
        other => other.to_string(),
    }
}

/// Prompt label for one or several categories.
fn Categories_Label(Categories: &[String], language: &str) -> String {
    if Categories.len() == 1 {
        return Category_Label(&Categories[0], language);
    }
    Categories
        .iter()
        .map(|Category| Category_Name(Category, language))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Canonical ids of the categories a request asks for, in display order.
/// An empty selection, or the old "mixed" value, means every category.
fn Selected_Categories(Req: &Generate_Request) -> Vec<String> {
    let mut Chosen: HashSet<&'static str> = HashSet::new();
    let mut Every_Category = Req.categories.is_empty();
    for Value in &Req.categories {
        let Normalized = Deaccent(&Value.trim().to_lowercase());
        if Normalized == "mixed" || Normalized == "mixte" {
            Every_Category = true;
        } else if let Some(Category) = Canonical_Category(Value) {
            Chosen.insert(Category);
        }
    }
    if Every_Category || Chosen.is_empty() {
        return Category_Identifiers
            .iter()
            .map(|Value| Value.to_string())
            .collect();
    }
    Category_Identifiers
        .iter()
        .filter(|Value| Chosen.contains(*Value))
        .map(|Value| Value.to_string())
        .collect()
}

fn Level_Label(level: &str) -> String {
    match level {
        "tous" | "" => "mixed CEFR levels: about 25% A1-A2, 50% B1-B2, 25% C1-C2".to_string(),
        l => format!("every question must be CEFR level {l} (set the `level` property to {l})"),
    }
}

// ───────────────────────────── parsing / validation ─────────────────────────────

/// Parses the raw text returned by an adapter into questions.
fn Parse_Batch(text: &str, Req: &Generate_Request) -> Result<Vec<Question>, String> {
    let cleaned = text.trim();
    let cleaned = cleaned
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();

    let raw: Raw_Batch = serde_json::from_str(cleaned)
        .map_err(|e| format!("Unreadable answer from the model ({e})."))?;

    let exercises = Is_Exercises(Req);
    let selected = Selected_Categories(Req);
    // In exercise style the notes are references; reproduced items are rejected.
    let bank = if exercises && Req.use_notes && !Req.notes.trim().is_empty() {
        Some(Reference_Bank(&Req.notes))
    } else {
        None
    };

    let mut out = Vec::with_capacity(raw.questions.len());
    let mut rejected = 0usize;
    for r in raw.questions {
        match Convert(r, &Req.level, exercises) {
            Ok(q) => {
                // An item outside the selected categories must never reach the test.
                if !selected.contains(&q.category) {
                    rejected += 1;
                    continue;
                }
                if Passage_Too_Short(&q, Req.passage_lines.clamp(1, 100)) {
                    rejected += 1;
                    continue;
                }
                if bank.as_ref().is_some_and(|b| Copies_References(&q, b)) {
                    rejected += 1;
                    continue;
                }
                out.push(q);
            }
            Err(_) => rejected += 1,
        }
    }

    // An all-rejected batch is not a parse error; the caller asks for replacements.
    if out.is_empty() && rejected == 0 {
        return Err("The model returned no valid question.".into());
    }
    Ok(out)
}

fn Convert(raw: Raw_Question, requested_level: &str, exercises: bool) -> Result<Question, String> {
    let text = raw.text.unwrap_or_default().trim().to_string();
    if text.chars().count() < 8 {
        return Err("stem too short".into());
    }

    let mut options: Vec<String> = raw
        .options
        .into_iter()
        .map(|o| o.trim().to_string())
        .filter(|o| !o.is_empty())
        .collect();
    if options.len() != 4 {
        return Err("not exactly 4 options".into());
    }

    let mut uniq: HashSet<String> = HashSet::new();
    if !options.iter().all(|o| uniq.insert(Key(o))) {
        return Err("duplicate options".into());
    }

    let correct = raw.correct_index.unwrap_or(99);
    if correct >= 4 {
        return Err("correct_index out of range".into());
    }

    // Shuffle the options so no answer pattern can ever show up.
    let mut items: Vec<(String, bool)> = options
        .drain(..)
        .enumerate()
        .map(|(i, o)| (o, i == correct))
        .collect();
    let mut rng = Rng::new();
    Shuffle(&mut items, &mut rng);
    let correct_index = items
        .iter()
        .position(|(_, c)| *c)
        .ok_or("correct answer lost")?;

    let mut category = Normalize_Category(raw.category.as_deref());
    // Models often file a verb-form item under grammar; the shape is decisive.
    if exercises && category == "grammar" && Has_Bracketed_Infinitive(&text) {
        category = "conjugation".to_string();
    }
    let level = Normalize_Level(raw.level.as_deref(), requested_level, &category);
    let passage = raw
        .passage
        .map(|p| p.trim().to_string())
        .filter(|p| p.chars().count() > 20);
    // Only comprehension items carry a document; a wrong shape is rejected.
    if exercises {
        if category == "comprehension" && passage.is_none() {
            return Err("comprehension item without a document".into());
        }
        if category != "comprehension" && passage.is_some() {
            return Err("standalone item carrying a document".into());
        }
    }

    Ok(Question {
        id: 0,
        category,
        level,
        passage,
        text,
        options: items.into_iter().map(|(o, _)| o).collect(),
        correct_index,
        explanation: raw.explanation.unwrap_or_default().trim().to_string(),
    })
}

/// True when a stem is a gap sentence whose bracketed hint is an infinitive.
fn Has_Bracketed_Infinitive(text: &str) -> bool {
    if !text.contains('_') {
        return false;
    }
    let Some(start) = text.find('(') else {
        return false;
    };
    let rest = &text[start + 1..];
    let Some(end) = rest.find(')') else {
        return false;
    };
    let inside = rest[..end].trim().to_lowercase();
    let word = inside.split_whitespace().last().unwrap_or("");
    let word = word.trim_matches(|c: char| !c.is_alphabetic());
    word.chars().count() >= 3
        && ["ar", "er", "ir", "re", "oir", "en"]
            .iter()
            .any(|suffix| word.ends_with(suffix))
}

/// Canonical id of a category label, ignoring case, accents and the model's wording.
fn Canonical_Category(raw: &str) -> Option<&'static str> {
    let n = Deaccent(&raw.trim().to_lowercase());
    match n.as_str() {
        "grammar" | "grammaire" | "gramatica" | "grammatik" | "grammatica" => Some("grammar"),
        "vocabulary" | "vocabulaire" | "vocabulario" | "wortschatz" | "lessico" | "lexique" => {
            Some("vocabulary")
        }
        "conjugation" | "conjugaison" | "conjugacion" | "konjugation" | "coniugazione" => {
            Some("conjugation")
        }
        "comprehension"
        | "comprehension ecrite"
        | "reading"
        | "reading comprehension"
        | "lecture" => Some("comprehension"),
        "culture" | "culture generale" | "general culture" | "general knowledge"
        | "civilisation" => Some("culture"),
        _ => None,
    }
}

fn Normalize_Category(raw: Option<&str>) -> String {
    Canonical_Category(raw.unwrap_or_default())
        .unwrap_or("vocabulary")
        .to_string()
}

fn Normalize_Level(raw: Option<&str>, requested: &str, category: &str) -> String {
    let up = raw.unwrap_or_default().trim().to_uppercase();
    let up = Deaccent(&up);
    for l in ["A1", "A2", "B1", "B2", "C1", "C2"] {
        if up == l {
            return l.to_string();
        }
    }
    let Req = Deaccent(&requested.trim().to_uppercase());
    for l in ["A1", "A2", "B1", "B2", "C1", "C2"] {
        if Req == l {
            return l.to_string();
        }
    }
    // Mixed levels: attribute a plausible one.
    match category {
        "culture" | "comprehension" => "B1",
        "grammar" | "conjugation" => "A2",
        _ => "B1",
    }
    .to_string()
}

// ───────────────────────────── utilities ─────────────────────────────

fn Truncate(s: &str, max: usize) -> String {
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i >= max {
            out.push('…');
            break;
        }
        out.push(c);
    }
    out
}

/// Dedup key: lower-cased, accent-free and punctuation-free.
fn Key(s: &str) -> String {
    Deaccent(&s.to_lowercase())
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn Deaccent(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' => 'a',
            'À' | 'Á' | 'Â' | 'Ä' | 'Ã' => 'A',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'È' | 'É' | 'Ê' | 'Ë' => 'E',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'Ì' | 'Í' | 'Î' | 'Ï' => 'I',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'Ò' | 'Ó' | 'Ô' | 'Ö' | 'Õ' => 'O',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'Ù' | 'Ú' | 'Û' | 'Ü' => 'U',
            'ç' => 'c',
            'Ç' => 'C',
            'œ' => 'œ',
            other => other,
        })
        .collect()
}

/// Small xorshift64* generator used to shuffle answer options.
struct Rng(u64);

impl Rng {
    fn new() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E3779B97F4A7C15);
        Rng(nanos | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        if n <= 1 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }
}

fn Shuffle<T>(items: &mut [T], rng: &mut Rng) {
    if items.len() < 2 {
        return;
    }
    for i in (1..items.len()).rev() {
        let j = rng.below(i + 1);
        items.swap(i, j);
    }
}

// ───────────────────────────── tests ─────────────────────────────

#[cfg(test)]
mod Tests {
    use super::*;
    use crate::Providers::{Gemini_Extract, Http_Error, Sanitize};
    use std::time::Duration;

    fn Req() -> Generate_Request {
        Generate_Request {
            count: 8,
            categories: Category_Identifiers
                .iter()
                .map(|Value| Value.to_string())
                .collect(),
            level: "B1".into(),
            language: "fr".into(),
            language_name: "French".into(),
            use_notes: false,
            style: "classic".into(),
            notes: String::new(),
            passage_lines: 3,
            provider: Provider_Cfg::new("gemini", "test-key", "", "gemini-3.5-flash-lite"),
        }
    }

    /// Two valid questions, as the model would return them.
    fn Sample_Json() -> &'static str {
        r#"{"questions":[
          {"category":"grammar","level":"B1","passage":"","text":"Quelle phrase est correctement écrite ?",
           "options":["Il va au marché.","Il vas au marché.","Il allons au marché.","Il allez au marché."],
           "correct_index":0,"explanation":"« Il va » : agreement of the verb aller in the third person singular."},
          {"category":"vocabulary","level":"A2","passage":"","text":"Quel mot est un synonyme de « rapide » ?",
           "options":["lent","vif","lourd","faible"],
           "correct_index":1,"explanation":"« Vif » means fast; the others are antonyms or unrelated."}
        ]}"#
    }

    // ── schema / prompt ──

    #[test]
    fn Strict_And_Loose_Schemas_Are_Well_Formed() {
        let strict = Schema(true);
        assert_eq!(strict["type"], "object");
        assert_eq!(strict["required"][0], "questions");
        assert_eq!(strict["additionalProperties"], false);
        let item = &strict["properties"]["questions"]["items"];
        assert_eq!(item["additionalProperties"], false);
        assert_eq!(item["properties"]["options"]["type"], "array");

        let loose = Schema(false);
        assert_eq!(loose["required"][0], "questions");
        assert!(loose["properties"]["questions"]["items"]
            .get("additionalProperties")
            .is_none());
    }

    #[test]
    fn Prompt_Contains_Rules_And_Stems() {
        let r = Req();
        let stems = vec!["Comment dit-on « book » en français ?".to_string()];
        let p = Build_Prompt(&r, 4, &stems, false);
        assert!(p.contains("exactly 4 multiple-choice questions"));
        assert!(p.contains("in French"));
        assert!(p.contains("grammar"));
        assert!(p.contains("B1"));
        assert!(p.contains("DO NOT REPEAT"));
        assert!(p.contains("book"));
        assert!(p.contains("about 3 printed lines"));
        assert!(p.contains("roughly 36 words"));

        let retry = Build_Prompt(&r, 4, &[], true);
        assert!(retry.contains("your previous answer could not be used"));
    }

    #[test]
    fn Prompt_Uses_The_Requested_Passage_Length() {
        let mut r = Req();
        r.passage_lines = 1;
        let one = Build_Prompt(&r, 4, &[], false);
        assert!(one.contains("about 1 printed line"));
        assert!(one.contains("roughly 12 words"));
        r.passage_lines = 7;
        let seven = Build_Prompt(&r, 4, &[], false);
        assert!(seven.contains("about 7 printed lines"));
        assert!(seven.contains("roughly 84 words"));
        r.passage_lines = 500;
        assert!(Build_Prompt(&r, 4, &[], false).contains("about 100 printed lines"));
    }

    #[test]
    fn Prompt_Adapts_To_The_Test_Language() {
        let mut r = Req();
        r.language = "de".into();
        r.language_name = "German".into();
        r.categories = vec!["culture".into()];
        r.level = "tous".into();
        let p = Build_Prompt(&r, 8, &[], false);
        assert!(p.contains("in German"));
        assert!(p.contains("German is spoken"));
        assert!(p.contains("mixed CEFR levels"));

        // Every language gets its own culture flavour, without special cases.
        let mut english = Req();
        english.language = "en".into();
        english.language_name = "English".into();
        english.categories = vec!["culture".into()];
        let english_prompt = Build_Prompt(&english, 8, &[], false);
        assert!(english_prompt.contains("where English is spoken"));
    }

    #[test]
    fn Category_And_Level_Labels() {
        let en = "English";
        assert!(Category_Label("comprehension", en).contains("passage"));
        assert!(Category_Label("grammar", en).contains("only"));
        assert!(Category_Label("culture", en).contains("where English is spoken"));
        let several = Categories_Label(&["grammar".into(), "vocabulary".into()], en);
        assert!(several.contains("grammar") && several.contains("vocabulary"));
        assert!(Level_Label("C2").contains("C2"));
        assert!(Level_Label("tous").contains("A1-A2"));
    }

    #[test]
    fn Prompt_Uses_The_Notes_As_Source_Material() {
        let mut r = Req();
        r.use_notes = true;
        r.notes = "avoir l'air = to seem\nfaire la grasse matinée = to sleep in".into();
        let p = Build_Prompt(&r, 6, &[], false);
        assert!(p.contains("SOURCE MATERIAL"));
        assert!(p.contains("faire la grasse matinée"));
        assert!(p.contains("never invent content absent"));
        // the category selector still applies in notes mode
        r.categories = vec!["grammar".into()];
        let p = Build_Prompt(&r, 6, &[], false);
        assert!(p.contains("Category: grammar only"));
        assert!(p.contains("Skip any note that cannot produce the requested category"));

        // Several categories are named in the same header.
        let mut several = r.clone();
        several.categories = vec!["grammar".into(), "vocabulary".into()];
        let p = Build_Prompt(&several, 6, &[], false);
        assert!(p.contains("Categories: grammar, vocabulary."));

        // notes are sent in full, without any character cap.
        let mut big = r.clone();
        big.notes = "x".repeat(80_000);
        let p = Build_Prompt(&big, 6, &[], false);
        assert!(
            p.contains(&"x".repeat(80_000)),
            "the whole notes text is kept"
        );
        let material = p.find("SOURCE MATERIAL").expect("material block present");
        assert!(
            !p[material..].contains('…'),
            "the notes are not replaced with an ellipsis"
        );

        // use_notes with empty notes falls back to the category line.
        let mut empty = Req();
        empty.use_notes = true;
        empty.categories = vec!["grammar".into()];
        empty.notes = "   ".into();
        let p = Build_Prompt(&empty, 6, &[], false);
        assert!(!p.contains("SOURCE MATERIAL"));
        assert!(p.contains("Category: grammar only"));
    }

    #[test]
    fn Exercises_Prompt_Mixes_Document_And_Standalone_Exercises() {
        let mut r = Req();
        r.style = "exercises".into();
        let p = Build_Prompt(&r, 5, &[], false);
        assert!(p.contains("exercise-style items"));
        assert!(p.contains("SEPARATE exercises of different kinds"));
        assert!(p.contains("A) COMPREHENSION ITEM"));
        assert!(p.contains("B) STANDALONE ITEM"));
        assert!(p.contains("ALWAYS an empty string"));
        assert!(p.contains("follows this order"));
        assert!(p.contains("comprehension, grammar, vocabulary, grammar, conjugation"));
        assert!(p.contains("one item in eight"));
        assert!(p.contains("conjugation:"));
        assert!(p.contains("natural spoken language"));
        // No material pasted: no reference list and no source-material block.
        assert!(!p.contains("STYLE REFERENCES"));
        assert!(!p.contains("SOURCE MATERIAL"));

        // Pasted material is treated only as a style reference.
        r.use_notes = true;
        r.notes = "1. Question:\nUne annonce. Cliquez sur votre réponse\nA. x (Correct)".into();
        let p = Build_Prompt(&r, 5, &[], false);
        assert!(p.contains("STYLE REFERENCES"));
        assert!(p.contains("never copy, translate, paraphrase"));
        assert!(p.contains("Cliquez sur votre réponse"));
        assert!(!p.contains("SOURCE MATERIAL"));
        assert!(!p.contains("The questions MUST be based on this material"));

        // Only a short sample of the bank is sent, never the whole bank.
        let mut big = r.clone();
        big.notes = "x".repeat(20_000);
        let p = Build_Prompt(&big, 5, &[], false);
        assert!(p.contains(&"x".repeat(Reference_Max_Chars)));
        assert!(!p.contains(&"x".repeat(Reference_Max_Chars + 1)));
    }

    #[test]
    fn Exercises_Can_Focus_On_One_Category() {
        for (cat, needle) in [
            ("grammar", "always \"grammar\""),
            ("vocabulary", "always \"vocabulary\""),
            ("conjugation", "always \"conjugation\""),
            ("comprehension", "always \"comprehension\""),
            ("culture", "always \"culture\""),
        ] {
            let mut r = Req();
            r.style = "exercises".into();
            r.categories = vec![cat.into()];
            let p = Build_Prompt(&r, 3, &[], false);
            assert!(p.contains(needle), "{cat}: {p}");
        }
    }

    #[test]
    fn Exercises_Plan_Uses_Exactly_The_Selected_Categories() {
        let mut r = Req();
        r.style = "exercises".into();
        r.categories = vec!["grammar".into(), "vocabulary".into()];
        let p = Build_Prompt(&r, 4, &[], false);
        assert!(p.contains(
            "follows this order, one per question: grammar, vocabulary, grammar, vocabulary"
        ));
        assert!(p.contains("- grammar: tests ONE grammar point"));
        assert!(p.contains("- vocabulary: tests ONE word"));
        assert!(!p.contains("- comprehension:"));
        assert!(!p.contains("A) COMPREHENSION ITEM"));

        // The old "mixed" value still means every category.
        r.categories = vec!["mixed".into()];
        assert_eq!(Selected_Categories(&r).len(), Category_Identifiers.len());
    }

    #[test]
    fn Items_Outside_The_Selection_Are_Rejected() {
        let mut r = Req();
        r.categories = vec!["grammar".into()];
        let qs = Parse_Batch(Sample_Json(), &r).expect("rejections are not a parse error");
        assert_eq!(qs.len(), 1);
        assert_eq!(qs[0].category, "grammar");
    }

    #[test]
    fn Standalone_Categories_Are_Not_Asked_For_A_Document() {
        for cat in ["grammar", "vocabulary", "conjugation", "culture"] {
            let mut r = Req();
            r.style = "exercises".into();
            r.categories = vec![cat.into()];
            let p = Build_Prompt(&r, 3, &[], false);
            assert!(p.contains("STANDALONE ITEM"), "{cat}: no standalone shape");
            assert!(
                !p.contains("A) COMPREHENSION ITEM"),
                "{cat}: a document shape is offered"
            );
            assert!(p.contains("ALWAYS an empty string"));
        }

        // Only comprehension items are built on a document.
        let mut r = Req();
        r.style = "exercises".into();
        r.categories = vec!["comprehension".into()];
        let p = Build_Prompt(&r, 3, &[], false);
        assert!(p.contains("A) COMPREHENSION ITEM"));
        assert!(!p.contains("B) STANDALONE ITEM"));
    }

    #[test]
    fn Style_References_Are_Sampled_Across_The_Bank() {
        let mut r = Req();
        r.style = "exercises".into();
        r.use_notes = true;
        r.notes = (1..=6)
            .map(|i| {
                format!(
                    "{i}. Question:\nMARQUEUR-{i} un document numéro {i} assez long pour \
                     ressembler à un vrai exercice de compréhension.\nCliquez sur votre réponse\n\
                     A. a (Correct)\nB. b\nC. c\nD. d\n\n"
                )
            })
            .collect();

        let p = Build_Prompt(&r, 5, &[], false);
        assert!(p.contains("MARQUEUR-1"), "first reference included");
        assert!(p.contains("MARQUEUR-3"), "a middle reference included");
        assert!(p.contains("MARQUEUR-5"), "a later reference included");
        assert!(!p.contains("MARQUEUR-2"), "the bank is not sent whole");
        assert!(!p.contains("MARQUEUR-6"));
    }

    #[test]
    fn Copied_Items_Are_Rejected_And_New_Ones_Kept() {
        let mut r = Req();
        r.style = "exercises".into();
        r.use_notes = true;
        r.notes = "1. Question:\n\
                   À la gare, une voyageuse demande à l'agent si le train de dix-sept heures \
                   partira malgré la grève annoncée ce matin.\n\
                   Que veut savoir la voyageuse ?\n\
                   Cliquez sur votre réponse\n\
                   A. Si son train part malgré la grève (Correct)\n\
                   B. Le prix du billet\n\
                   C. Où se trouve la sortie\n\
                   D. L'heure d'ouverture du guichet\n\n\
                   2. Question:\n\
                   Au marché, un client compare deux fromages et demande lequel est le plus \
                   affiné avant d'en acheter une part.\n\
                   Que compare le client ?\n\
                   Cliquez sur votre réponse\n\
                   A. Deux fromages (Correct)\n\
                   B. Deux pains\n\
                   C. Deux vins\n\
                   D. Deux poissons\n"
            .into();

        let copy = r#"{
            "questions": [
                {
                    "category": "comprehension",
                    "level": "B1",
                    "passage": "À la gare, une voyageuse demande à l'agent si le train de dix-sept heures partira malgré la grève annoncée ce matin.",
                    "text": "Que veut savoir la voyageuse ?",
                    "options": ["Si son train part malgré la grève", "Le prix du billet", "Où se trouve la sortie", "L'heure d'ouverture du guichet"],
                    "correct_index": 0,
                    "explanation": "La voyageuse s'inquiète du départ de son train."
                }
            ]
        }"#;
        let qs = Parse_Batch(copy, &r).expect("an all-copy batch is not a parse error");
        assert!(qs.is_empty(), "the copied question is rejected");

        let mixed = r#"{
            "questions": [
                {
                    "category": "comprehension",
                    "level": "B1",
                    "passage": "À la gare, une voyageuse demande à l'agent si le train de dix-sept heures partira malgré la grève annoncée ce matin.",
                    "text": "Que veut savoir la voyageuse ?",
                    "options": ["Si son train part malgré la grève", "Le prix du billet", "Où se trouve la sortie", "L'heure d'ouverture du guichet"],
                    "correct_index": 0,
                    "explanation": "La voyageuse s'inquiète du départ de son train."
                },
                {
                    "category": "comprehension",
                    "level": "B1",
                    "passage": "À la bibliothèque municipale, une étudiante cherche un ouvrage sur les oiseaux migrateurs et demande à la bibliothécaire si elle peut le réserver pour la semaine prochaine.",
                    "text": "Que souhaite faire l'étudiante ?",
                    "options": ["Réserver un livre", "Rendre un livre", "Payer une amende", "S'inscrire à un atelier"],
                    "correct_index": 0,
                    "explanation": "Elle demande à réserver l'ouvrage pour la semaine suivante."
                }
            ]
        }"#;
        let qs = Parse_Batch(mixed, &r).expect("the fresh question is kept");
        assert_eq!(qs.len(), 1, "only the new question survives");
        assert!(
            qs[0]
                .passage
                .as_deref()
                .unwrap_or("")
                .contains("bibliothèque"),
            "the new question is the one kept"
        );
    }

    // ── parsing / validation ──

    #[test]
    fn Parses_Valid_Answer() {
        let qs = Parse_Batch(Sample_Json(), &Req()).expect("valid batch");
        assert_eq!(qs.len(), 2);
        for q in &qs {
            assert_eq!(q.options.len(), 4);
            assert!(q.correct_index < 4);
            assert!(!q.text.is_empty());
            assert!(!q.explanation.is_empty());
            assert!(!q.level.is_empty());
        }
        // The correct answer stays consistent after the shuffle.
        let q = &qs[0];
        assert_eq!(q.options[q.correct_index], "Il va au marché.");
    }

    #[test]
    fn Parses_Json_Wrapped_In_A_Fence() {
        let body = format!("```json\n{}\n```", Sample_Json());
        let qs = Parse_Batch(&body, &Req()).expect("markdown block accepted");
        assert_eq!(qs.len(), 2);
    }

    #[test]
    fn Invalid_Json_Gives_A_Clear_Error() {
        let e = Parse_Batch("{ not json }", &Req()).unwrap_err();
        assert!(e.contains("Unreadable"), "message: {e}");
    }

    #[test]
    fn Answer_With_Only_Invalid_Items_Is_Retried() {
        // Everything was rejected: an empty batch asks for replacements, it is not an error.
        let body = r#"{"questions":[{"text":"short","options":["a"],"correct_index":9}]}"#;
        let qs = Parse_Batch(body, &Req()).expect("rejections are not a parse error");
        assert!(qs.is_empty());

        // A batch with no item at all is still an error.
        let empty = Parse_Batch(r#"{"questions":[]}"#, &Req()).unwrap_err();
        assert!(empty.contains("no valid question"), "message: {empty}");
    }

    #[test]
    fn Rejects_Invalid_Options() {
        let base = |text: &str, options: Vec<&str>, ci: usize| Raw_Question {
            category: None,
            level: None,
            passage: None,
            text: Some(text.into()),
            options: options.into_iter().map(String::from).collect(),
            correct_index: Some(ci),
            explanation: None,
        };

        assert!(Convert(base("t", vec!["a", "b", "c", "d"], 0), "B1", false).is_err());
        assert!(Convert(
            base(
                "A stem long enough to pass validation.",
                vec!["a", "b", "c"],
                0
            ),
            "B1",
            false
        )
        .is_err());
        assert!(Convert(
            base(
                "A stem long enough to pass validation.",
                vec!["a", "a", "b", "c"],
                0
            ),
            "B1",
            false
        )
        .is_err());
        assert!(Convert(
            base(
                "A stem long enough to pass validation.",
                vec!["a", "b", "c", "d"],
                7
            ),
            "B1",
            false
        )
        .is_err());
    }

    #[test]
    fn Normalises_Category_And_Level() {
        assert_eq!(Normalize_Category(Some("Grammar")), "grammar");
        assert_eq!(Normalize_Category(Some("grammaire")), "grammar");
        assert_eq!(Normalize_Category(Some("VOCABULARY")), "vocabulary");
        assert_eq!(
            Normalize_Category(Some("reading comprehension")),
            "comprehension"
        );
        assert_eq!(Normalize_Category(None), "vocabulary");
        assert_eq!(Normalize_Level(Some("b1"), "C2", "culture"), "B1");
        assert_eq!(Normalize_Level(Some("nonsense"), "C2", "culture"), "C2");
        assert_eq!(Normalize_Level(None, "tous", "grammar"), "A2");
        assert_eq!(Normalize_Level(None, "tous", "culture"), "B1");
    }

    #[test]
    fn Too_Short_Passage_Is_Dropped() {
        let mk = |passage: Option<&str>| Raw_Question {
            category: None,
            level: None,
            passage: passage.map(String::from),
            text: Some("A stem long enough to pass validation.".into()),
            options: vec!["a".into(), "b".into(), "c".into(), "d".into()],
            correct_index: Some(0),
            explanation: None,
        };
        assert!(Convert(mk(Some("short")), "B1", false)
            .unwrap()
            .passage
            .is_none());
        let long = "A reading passage long enough to be kept for the comprehension question.";
        assert!(Convert(mk(Some(long)), "B1", false)
            .unwrap()
            .passage
            .is_some());
    }

    #[test]
    fn Passages_Far_Shorter_Than_The_Requested_Length_Are_Rejected() {
        let mut r = Req();
        r.style = "exercises".into();
        r.categories = vec!["comprehension".into()];
        r.passage_lines = 100;
        let item = r#"{"questions":[{"category":"comprehension","level":"B1",
            "passage":"Loin d'être un simple gadget, la généralisation du travail à distance rebat les cartes de notre rapport à l'emploi et transforme nos entreprises.",
            "text":"Que provoque la généralisation du travail à distance ?",
            "options":["Une mutation profonde","Une baisse des salaires","Une hausse du chômage","Un retour au bureau"],
            "correct_index":0,"explanation":"Le texte parle d'une profonde mutation."}]}"#;
        let qs = Parse_Batch(item, &r).expect("rejections are not a parse error");
        assert!(qs.is_empty(), "a 25-word passage is not 100 lines");

        // A short request keeps accepting passages of the usual size.
        r.passage_lines = 3;
        let qs = Parse_Batch(item, &r).expect("a 3-line passage is accepted");
        assert_eq!(qs.len(), 1);
    }

    #[test]
    fn Exercises_Items_Keep_Their_Shape() {
        let mk = |category: &str, passage: Option<&str>| Raw_Question {
            category: Some(category.into()),
            level: Some("B1".into()),
            passage: passage.map(String::from),
            text: Some("Hier, elle ___ au marché avant la fermeture.".into()),
            options: vec!["a".into(), "b".into(), "c".into(), "d".into()],
            correct_index: Some(0),
            explanation: Some("Le passé composé convient ici.".into()),
        };
        let doc = "Bonjour, je voudrais un billet pour Marseille. Vous partez quand ? Lundi.";

        // A comprehension item needs its document, and only it may have one.
        assert!(Convert(mk("comprehension", None), "B1", true).is_err());
        assert!(Convert(mk("comprehension", Some(doc)), "B1", true).is_ok());
        for cat in ["grammar", "vocabulary", "conjugation", "culture"] {
            assert!(
                Convert(mk(cat, Some(doc)), "B1", true).is_err(),
                "{cat}: a document must be rejected"
            );
            let q = Convert(mk(cat, None), "B1", true).expect("standalone item is valid");
            assert!(q.passage.is_none());
        }

        // Classic style keeps accepting both shapes.
        assert!(Convert(mk("grammar", Some(doc)), "B1", false).is_ok());
    }

    #[test]
    fn Verb_Form_Items_Labelled_Grammar_Are_Reclassified() {
        let mk = |text: &str| Raw_Question {
            category: Some("grammar".into()),
            level: Some("B1".into()),
            passage: None,
            text: Some(text.into()),
            options: vec![
                "allais".into(),
                "allait".into(),
                "allé".into(),
                "aller".into(),
            ],
            correct_index: Some(1),
            explanation: Some("Le passé composé convient ici.".into()),
        };

        let q = Convert(mk("Hier, elle (aller) ___ au marché."), "B1", true).unwrap();
        assert_eq!(q.category, "conjugation");

        // A gap sentence without an infinitive hint keeps its grammar label.
        let q = Convert(mk("Il ___ au marché chaque matin."), "B1", true).unwrap();
        assert_eq!(q.category, "grammar");

        // Classic style is left alone: labels there are descriptive only.
        let q = Convert(mk("Hier, elle (aller) ___ au marché."), "B1", false).unwrap();
        assert_eq!(q.category, "grammar");
    }

    // ── dedup / shuffle ──

    #[test]
    fn Dedup_Key_Normalises() {
        assert_eq!(Key("Le Chien !"), Key("le chien"));
        assert_eq!(Key("Ça va ?"), Key("ca va"));
        assert_ne!(Key("chien"), Key("chat"));
    }

    #[test]
    fn Shuffle_Keeps_The_Correct_Answer() {
        let options = ["correct", "wrong1", "wrong2", "wrong3"];
        for _ in 0..20 {
            let mut items: Vec<(String, bool)> = options
                .iter()
                .map(|o| (o.to_string(), *o == "correct"))
                .collect();
            Shuffle(&mut items, &mut Rng::new());
            let ci = items.iter().position(|(_, c)| *c).unwrap();
            assert_eq!(items[ci].0, "correct");
            assert_eq!(items.len(), 4);
        }
    }

    // ── adapter answers ──

    #[test]
    fn Gemini_Answers_Are_Extracted() {
        let ok = format!(
            r#"{{"candidates":[{{"content":{{"parts":[{{"text":{}}}]}}}}]}}"#,
            serde_json::to_string(Sample_Json()).unwrap()
        );
        let v: Value = serde_json::from_str(&ok).unwrap();
        let text = Gemini_Extract(&v).expect("text extracted");
        assert!(text.contains("\"questions\""));

        // Thought parts are skipped.
        let thought = r#"{"candidates":[{"content":{"parts":[{"thought":true,"text":"hmm"},{"text":"{\"questions\":[]}"}]}}]}"#;
        let v: Value = serde_json::from_str(thought).unwrap();
        assert!(Gemini_Extract(&v).unwrap().contains("questions"));

        // Blocked request.
        let blocked: Value =
            serde_json::from_str(r#"{"promptFeedback":{"blockReason":"SAFETY"},"candidates":[]}"#)
                .unwrap();
        let e = Gemini_Extract(&blocked).unwrap_err();
        assert!(e.contains("safety filters"), "message: {e}");

        // Truncated answer.
        let empty: Value = serde_json::from_str(
            r#"{"candidates":[{"content":{"parts":[]},"finishReason":"MAX_TOKENS"}]}"#,
        )
        .unwrap();
        let e = Gemini_Extract(&empty).unwrap_err();
        assert!(e.contains("truncated"), "message: {e}");
    }

    // ── error mapping ──

    #[test]
    fn Http_Errors_Are_Explicit() {
        assert!(Http_Error(400, "API key not valid", "m")
            .contains("Invalid application programming interface key"));
        assert!(Http_Error(403, "", "m").contains("access denied"));
        assert!(Http_Error(404, "", "gemini-x").contains("gemini-x"));
        assert!(Http_Error(429, "RESOURCE_EXHAUSTED", "m").contains("quota"));
        assert!(Http_Error(503, "", "m").contains("unavailable"));
        assert!(Http_Error(418, "", "m").contains("418"));
    }

    #[test]
    fn Sanitize_Masks_Application_Programming_Interface_Keys() {
        let Key = "AIzaSyAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
        let msg = Sanitize(&format!("error: key {Key} rejected"));
        assert!(!msg.contains(Key), "the key must be hidden: {msg}");
        assert!(msg.contains("[key hidden]"));
        assert!(msg.contains("rejected"));
    }

    #[test]
    fn Sanitize_Handles_Empty_Body() {
        assert_eq!(Sanitize(""), "empty response");
        assert_eq!(Sanitize("clean text"), "clean text");
    }

    // ── live round-trips ─────────────────────────────────────────────────

    fn Assert_Batch_Shape(batch: &[Question], requested: usize) {
        assert!(!batch.is_empty(), "at least one question");
        assert!(batch.len() <= requested, "not more than requested");
        let mut positions = HashSet::new();
        for q in batch {
            assert!(q.text.chars().count() >= 8, "stem: {}", q.text);
            assert_eq!(q.options.len(), 4, "4 options");
            assert!(q.correct_index < 4);
            assert!(!q.explanation.is_empty(), "explanation present");
            assert!(
                matches!(
                    q.category.as_str(),
                    "grammar" | "vocabulary" | "conjugation" | "comprehension" | "culture"
                ),
                "normalised category: {}",
                q.category
            );
            assert!(
                matches!(q.level.as_str(), "A1" | "A2" | "B1" | "B2" | "C1" | "C2"),
                "level: {}",
                q.level
            );
            positions.insert(q.correct_index);
        }
        if batch.len() >= 3 {
            assert!(
                positions.len() >= 2,
                "correct-answer positions too uniform: {positions:?}"
            );
        }
    }

    async fn Live_Batch(cfg: Provider_Cfg, n: usize) -> Result<Vec<Question>, String> {
        let client = reqwest::Client::builder()
            .timeout(Timeout)
            .user_agent("lingua/0.1")
            .build()
            .unwrap();
        let cancel = AtomicBool::new(false);
        let Req = Generate_Request {
            count: n as u32,
            categories: Vec::new(),
            level: "tous".into(),
            language: "fr".into(),
            language_name: "French".into(),
            use_notes: false,
            style: "classic".into(),
            notes: String::new(),
            passage_lines: 3,
            provider: cfg,
        };
        Request_Batch(&cancel, &client, &Req, n, &[]).await
    }

    /// Live Gemini round-trip; skipped silently without GEMINI_API_KEY.
    #[tokio::test]
    async fn Live_Gemini() {
        let Key = match std::env::var("GEMINI_API_KEY") {
            Ok(k) if !k.trim().is_empty() => k,
            _ => {
                eprintln!("skipped: GEMINI_API_KEY missing");
                return;
            }
        };
        let cfg = Provider_Cfg::new("gemini", &Key, "", "gemini-3.5-flash-lite");
        let batch = Live_Batch(cfg, 3).await.expect("batch generated");
        Assert_Batch_Shape(&batch, 3);
    }

    /// Live OpenAI round-trip, skipped without OPENAI_API_KEY; base URL and model are optional.
    #[tokio::test]
    async fn Live_Openai() {
        let Key = match std::env::var("OPENAI_API_KEY") {
            Ok(k) if !k.trim().is_empty() => k,
            _ => {
                eprintln!("skipped: OPENAI_API_KEY missing");
                return;
            }
        };
        let base = std::env::var("OPENAI_BASE_URL").unwrap_or_default();
        let model = std::env::var("OPENAI_MODEL").unwrap_or_else(|_| "gpt-4o-mini".to_string());
        let cfg = Provider_Cfg::new("openai", &Key, &base, &model);
        let batch = Live_Batch(cfg, 3).await.expect("batch generated");
        Assert_Batch_Shape(&batch, 3);
    }

    /// Live Anthropic round-trip; skipped without ANTHROPIC_API_KEY.
    #[tokio::test]
    async fn Live_Anthropic() {
        let Key = match std::env::var("ANTHROPIC_API_KEY") {
            Ok(k) if !k.trim().is_empty() => k,
            _ => {
                eprintln!("skipped: ANTHROPIC_API_KEY missing");
                return;
            }
        };
        let model =
            std::env::var("ANTHROPIC_MODEL").unwrap_or_else(|_| "claude-haiku-4-5".to_string());
        let cfg = Provider_Cfg::new("anthropic", &Key, "", &model);
        let batch = Live_Batch(cfg, 3).await.expect("batch generated");
        Assert_Batch_Shape(&batch, 3);
    }

    /// Local Ollama round-trip; skipped when the daemon is not reachable.
    #[tokio::test]
    async fn Live_Ollama() {
        let base = std::env::var("OLLAMA_HOST").unwrap_or_else(|_| "http://127.0.0.1:11434".into());
        let reachable = reqwest::Client::builder()
            .timeout(Duration::from_secs(3))
            .build()
            .unwrap()
            .get(format!("{}/api/tags", base.trim_end_matches('/')))
            .send()
            .await;
        if reachable.is_err() {
            eprintln!("skipped: no Ollama daemon at {base}");
            return;
        }
        let model = std::env::var("OLLAMA_MODEL").unwrap_or_else(|_| "llama3.2".into());
        let cfg = Provider_Cfg::new("ollama", "", &base, &model);
        let batch = Live_Batch(cfg, 2).await.expect("batch generated");
        Assert_Batch_Shape(&batch, 2);
    }
}
