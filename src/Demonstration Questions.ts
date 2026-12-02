// Demonstration question bank for the browser preview; real questions come from the AI providers.

import type { Question } from "./Types.ts";

export let Demonstration_Questions: Question[] = [
  {
    id: 1,
    category: "grammar",
    level: "B1",
    passage: "",
    text: "______ the teacher walked into the classroom, the students stood up.",
    options: ["As soon as", "Since", "During", "Ago"],
    correctIndex: 0,
    explanation:
      "\"As soon as\" marks the moment an action happens. \"Since\" introduces a period that has already started, and \"ago\" counts back from now, so neither fits here.",
  },
  {
    id: 2,
    category: "vocabulary",
    level: "B1",
    passage: "",
    text: "Which word is closest in meaning to \"dismayed\"?",
    options: ["upset", "surprised", "furious", "pleased"],
    correctIndex: 0,
    explanation:
      "\"Dismayed\" means troubled or deeply disappointed, so \"upset\" is the closest synonym. \"Surprised\" is about shock, and \"furious\" is about anger.",
  },
  {
    id: 3,
    category: "conjugation",
    level: "B1",
    passage: "",
    text: "If I had more time, I ______ to several countries.",
    options: ["travel", "will travel", "would travel", "was travelling"],
    correctIndex: 2,
    explanation:
      "The if-clause uses the past simple, so the result takes \"would\" plus the base verb: \"I would travel\". \"I travel\" states a real habit instead.",
  },
  {
    id: 4,
    category: "comprehension",
    level: "B1",
    passage:
      "Marie left Lyon three years ago to settle in Manchester. She now works there as an engineer for a public transport company.",
    text: "Where does Marie work today?",
    options: ["In Lyon", "In Manchester", "In London", "She does not work"],
    correctIndex: 1,
    explanation:
      "The text says she settled in Manchester and works there now, so Manchester is the answer.",
  },
  {
    id: 5,
    category: "culture",
    level: "A2",
    passage: "",
    text: "What is the capital of Australia?",
    options: ["Sydney", "Melbourne", "Canberra", "Perth"],
    correctIndex: 2,
    explanation:
      "Canberra has been the capital since 1913. Sydney and Melbourne are larger cities, but neither is the capital.",
  },
  {
    id: 6,
    category: "grammar",
    level: "B2",
    passage: "",
    text: "The town ______ I was born is very small.",
    options: ["that", "where", "which", "whose"],
    correctIndex: 1,
    explanation:
      "\"Where\" replaces a place in a relative clause. \"That\" and \"which\" would need to be the subject or object of the clause.",
  },
  {
    id: 7,
    category: "vocabulary",
    level: "A2",
    passage: "",
    text: "What is the opposite of \"to save\" (money)?",
    options: ["to waste", "to keep", "to earn", "to collect"],
    correctIndex: 0,
    explanation:
      "\"To waste\" means to spend or use something carelessly, which is the opposite of saving. The other three are close in meaning to saving or earning.",
  },
  {
    id: 8,
    category: "conjugation",
    level: "B2",
    passage: "",
    text: "He must ______ his work before he can go out.",
    options: ["finish", "finished", "will finish", "finishing"],
    correctIndex: 0,
    explanation:
      "A modal verb such as \"must\" is followed by the base form: \"must finish\". The other options are a past form, a future form and a gerund.",
  },
  {
    id: 9,
    category: "grammar",
    level: "A2",
    passage: "",
    text: "I prefer tea ______ coffee.",
    options: ["to", "than", "from", "over"],
    correctIndex: 0,
    explanation:
      "The verb \"prefer\" takes \"to\" when comparing two things: you prefer one thing to another. \"Than\" belongs with comparatives such as \"better\".",
  },
  {
    id: 10,
    category: "culture",
    level: "A1",
    passage: "",
    text: "Which river runs through London?",
    options: ["the Thames", "the Severn", "the Clyde", "the Mersey"],
    correctIndex: 0,
    explanation:
      "The Thames runs through London. The Severn is the longest river in the UK, the Clyde runs through Glasgow, and the Mersey through Liverpool.",
  },
  {
    id: 11,
    category: "comprehension",
    level: "A2",
    passage:
      "Because of a transport strike, the 8 a.m. train was cancelled. Passengers had to wait for the 10 a.m. service to leave.",
    text: "Why did the passengers wait?",
    options: [
      "Because the 8 a.m. train was cancelled",
      "Because they were late",
      "Because the 10 a.m. train left early",
      "Because they had forgotten their tickets",
    ],
    correctIndex: 0,
    explanation:
      "The text gives the reason directly: the 8 a.m. train was cancelled because of a strike, so they waited for the next one.",
  },
  {
    id: 12,
    category: "conjugation",
    level: "A2",
    passage: "",
    text: "Tomorrow we ______ our friends from Leeds.",
    options: ["see", "will see", "saw", "have seen"],
    correctIndex: 1,
    explanation:
      "\"Tomorrow\" calls for the future simple: \"we will see\". \"We see\" is present and \"saw\" is past, so neither matches the time.",
  },
  {
    id: 13,
    category: "grammar",
    level: "C1",
    passage: "",
    text: "Although he ______ very tired, he finished the report during the night.",
    options: ["is", "was", "were", "being"],
    correctIndex: 1,
    explanation:
      "\"Although\" introduces a clause with its own subject and verb, and the past tense matches the finished action: \"he was tired\". \"Were\" does not agree with \"he\", and \"being\" cannot be the main verb.",
  },
  {
    id: 14,
    category: "vocabulary",
    level: "B2",
    passage: "",
    text: "Watch out for false friends: \"eventually\" does not mean \"possibly\". It means:",
    options: ["in the end", "perhaps", "suddenly", "at least"],
    correctIndex: 0,
    explanation:
      "\"Eventually\" means \"in the end\" or \"finally\". \"Perhaps\" is closer to \"maybe\", which is a different idea.",
  },
  {
    id: 15,
    category: "culture",
    level: "A2",
    passage: "",
    text: "In a traditional British Sunday lunch, Yorkshire pudding is usually served ______ the main course.",
    options: ["with", "after", "instead of", "before dessert"],
    correctIndex: 0,
    explanation:
      "Yorkshire pudding is served with the roast as part of the main course, not as a dessert or a separate course.",
  },
  {
    id: 16,
    category: "vocabulary",
    level: "C1",
    passage: "",
    text: "Which word has the most formal register?",
    options: ["consider", "look at", "check out", "have a peek"],
    correctIndex: 0,
    explanation:
      "\"Consider\" belongs to a formal register. \"Have a peek\" is informal, \"check out\" is casual, and \"look at\" is neutral.",
  },
];
