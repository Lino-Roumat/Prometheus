# Prometheus

A desktop app for Windows to talk with AI models, on your own PC or online.

- Finds Strata, Ollama, LM Studio and llama.cpp by itself, with the models you already have.
- Connects to OpenRouter, OpenAI, Grok and similar services with your own key.
- Works on your projects, in a folder on your PC or a repository on GitHub, and asks before anything risky.
- Includes game development tools for maps, fights, cards, items, quests and progress.
- Uses the same skills as Claude: type `/grill-me` and your plan, get more from a link or a file, or make your own.
- Has an app for your Android phone, linked to your PC by scanning one code.
- Always shows whether a chat is local or cloud.
- Keeps everything on your PC, with a copy every day.

See [ARCHITECTURE.md](ARCHITECTURE.md) for how it is built.

## Reviewing the repository

The README and architecture describe the existing app. Release notes and past plans record earlier decisions. Use the current request for product goals. When auditing, distinguish observed behavior from requirements and flag any assumptions.

## Contributing

Use a pull request for changes. The owner handles merges and releases. Keep version changes, release notes and the tour for release preparation. Keep private data and keys out of code, tests and pull requests. Never weaken a test to make it pass.

See the [technical checks](ARCHITECTURE.md#checks) and [real-model test builds](trial/builds/README.md).
