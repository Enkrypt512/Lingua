// Frontend metadata for the AI providers (labels, key addresses and hints are translation keys).

import type { Provider_Metadata_Value } from "./Types.ts";

export let Provider_Identifiers = ["gemini", "openai", "anthropic", "ollama"];

export let Providers: Record<string, Provider_Metadata_Value> = {
  gemini: {
    id: "gemini",
    labelKey: "Provider.Gemini",
    keyHintKey: "Provider.Gemini.Key_Hint",
    modelHintKey: "Provider.Gemini.Model_Hint",
    keyUniformResourceLocatorKey: "Provider.Gemini.Key_Uniform_Resource_Locator",
    needsKey: true,
    customBaseUniformResourceLocator: false,
    defaultModel: "gemini-3.5-flash-lite",
    models: [
      "gemini-3.5-flash-lite",
      "gemini-3.6-flash",
      "gemini-3.5-flash",
      "gemini-3.8-flash",
      "gemini-3.1-flash-lite",
      "gemini-2.5-flash",
    ],
  },
  openai: {
    id: "openai",
    labelKey: "Provider.OpenAI",
    keyHintKey: "Provider.OpenAI.Key_Hint",
    modelHintKey: "Provider.OpenAI.Model_Hint",
    keyUniformResourceLocatorKey: "Provider.OpenAI.Key_Uniform_Resource_Locator",
    needsKey: true,
    customBaseUniformResourceLocator: true,
    defaultModel: "gpt-4o-mini",
    models: ["gpt-4o-mini", "gpt-4o", "gpt-4.1", "gpt-4.1-mini", "gpt-5", "gpt-5-mini"],
  },
  anthropic: {
    id: "anthropic",
    labelKey: "Provider.Anthropic",
    keyHintKey: "Provider.Anthropic.Key_Hint",
    modelHintKey: "Provider.Anthropic.Model_Hint",
    keyUniformResourceLocatorKey: "Provider.Anthropic.Key_Uniform_Resource_Locator",
    needsKey: true,
    customBaseUniformResourceLocator: true,
    defaultModel: "claude-haiku-4-5",
    models: ["claude-haiku-4-5", "claude-sonnet-4-5", "claude-opus-4-5", "claude-3-7-sonnet"],
  },
  ollama: {
    id: "ollama",
    labelKey: "Provider.Ollama",
    keyHintKey: "Provider.Ollama.Key_Hint",
    modelHintKey: "Provider.Ollama.Model_Hint",
    keyUniformResourceLocatorKey: "",
    needsKey: false,
    customBaseUniformResourceLocator: true,
    defaultModel: "llama3.2",
    models: ["llama3.2", "llama3.1", "qwen2.5", "mistral", "gemma2", "phi4"],
  },
};

export function Provider_Metadata(Identifier: string): Provider_Metadata_Value {
  return Providers[Identifier] || Providers.gemini;
}
