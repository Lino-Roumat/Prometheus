# Roadmap

What gets built next in Prometheus, in which order, and by whom. Claude and ChatGPT both work from this file.

[ARCHITECTURE.md](ARCHITECTURE.md) says how the app is built. Read it before you change code.

## Where things stand

As of 30 December 2026. Version 1.41.0 has step 2. Version 1.42.0 has steps 1, 3, 4 and 7. Version 1.43.0 has steps 5 and 6. Version 1.44.0 has steps 8 and 9. Version 1.45.0 has steps 10 and 12. Version 1.45.1 repairs threads in chats with a game.

| Step | Who | State |
| --- | --- | --- |
| 1. Restore a backup with one button | Claude | Done, merged in #80 |
| 2. Memory size of local models | Claude | Done, merged in #79 |
| 3. Thinking levels that fit each model | Claude | Done, merged in #81 and #85 |
| 4. A calmer chat | Claude | Done, merged in #84 |
| 5. See what Prometheus is doing | Claude | Done, merged in #87 |
| 6. Choose when Prometheus asks | Claude | Done, merged in #88 |
| 7. Your own instructions for every chat | ChatGPT | Done, merged in #83 |
| 8. Crafts and project files, clearly apart | Claude | Done, merged in #89 |
| 9. Projects without a main chat | Claude | Done, merged in #91 |
| 10. Watch it being built | Claude | Done, merged in #94 |
| **11. A first start that leads to a first answer** | **ChatGPT** | **Build this now** |
| 12. Word, Excel and PowerPoint in chat | ChatGPT | Done, merged in #95 |
| 12b. Repairs for step 12 | ChatGPT | Done, merged in #97 |
| 13 to 26 | Nobody yet | Not started |
| Games, connectors, phone app | Nobody | Wait. Lino decides first what they should be |

## Working side by side

1. **Build only a step that has your name on it.** Claude gives out the steps. When yours is merged, Lino tells you the next one.
2. **One step at a time.** One step is one branch and one pull request. Start from the newest `main`.
3. **Stay inside your step.** Don't repair or tidy other things on the way. Write what you found into the pull request.
4. **Look at the open pull requests first.** If one of them changes the same part of the app, keep your change small there and say so.
5. **Never merge, never push to `main`, never publish a release.** Lino does that.
6. **Leave out the version number, `releases/` and the tour.** They are added once, before a release, so that open pull requests don't clash.
7. **Don't change this file in a step.** Claude keeps it up to date.
8. **Never weaken a test to make it pass.** This repository is public, so no keys and no private data in code, tests or pull requests.

**A step is ready for review when**
- everything under its "Done when" is true,
- new behaviour has tests, and the checks in [ARCHITECTURE.md](ARCHITECTURE.md#checks) pass,
- it also works on the phone, which shows the same screens,
- the pull request says what changed for the user, and what you could **not** test.

Effort: **S** is a few days, **M** one to two weeks, **L** more. These are rough guesses.

## Now: safety and daily use

### 1. Restore a backup with one button
- **Goal:** "Use this backup" in Settings. It saves what is there today first.
- **Done when:** the installed Windows app goes back to an older backup and returns to today's data, without opening a folder.
- **Effort:** M

### 2. Memory size of local models
- **Goal:** choose how much a chat can hold in Ollama and LM Studio. For Strata and llama.cpp, show the size that is set there.
- **Done when:** the chosen size reaches the model app, and a model that does not fit says so clearly.
- **Effort:** M

### 3. Thinking levels that fit each model
- **Goal:** offer the levels a model really has, and grey out the others.
- **Done when:** Qwen4 in Strata offers Off, Low, High and X-High.
- **Effort:** S

### 4. A calmer chat
- **Goal:** the chat shows your words, the answer, and what needs you. The rest is one click away.
- **Done when:**
  - nothing sticks to the top while you scroll,
  - a file card only appears when the user asked for the file or the answer changed it,
  - used skills are listed in the work steps,
  - messages between conversations are one closed line that explains itself when opened,
  - the "Sealed off from your files" text is gone (the protection stays), and version arrows can be hidden,
  - a question that needs the user is never hidden.
- **Effort:** M

### 5. See what Prometheus is doing
- **Goal:** a moving icon on the current step of a list. "Reading" says what is read: the message, files or another conversation.
- **Done when:** the current step stands out, also with animation off, and each kind of reading has its own words.
- **Where:** `src/agent/ToDo.tsx`, `src/chat/status.ts`
- **Effort:** S

### 6. Choose when Prometheus asks
- **Goal:** one setting for creating, deleting and messaging conversations: **never** ask, ask for **creating and deleting only**, or **always** ask.
- **Done when:** a test shows each choice for creating, deleting and messaging. Questions about online models, programs and GitHub stay as they are.
- **Where:** `core/src/threads/give.rs`, `core/src/threads/tell.rs`, `core/src/inside/remove.rs`
- **Effort:** S

### 7. Your own instructions for every chat
- **Goal:** a text box in Settings where the user writes how Prometheus should answer and behave. It counts in every chat.
- **How:**
  - Projects already have instructions. Do it the same way.
  - The general text comes first, then the project's.
  - Show how long the text is, because a long one slows local models down.
  - Say under the box that the text also goes to online models when one is used.
  - An empty box changes nothing.
- **Done when:**
  - a new chat follows the text, with a local and an online model (the pretend ones in the tests count),
  - the text is still there after a restart,
  - tests cover a filled box, an empty box, and general plus project instructions together.
- **Where:** `core/src/chat/prompt.rs`, `core/src/chat/project.rs`, `src/settings/SettingsPage.tsx`, words in `src/text/`
- **Stay out of:** backups, thinking levels, file cards and the chat layout
- **Effort:** S

## Next: projects, then friends

### 8. Crafts and project files, clearly apart
- **Goal:** creations get the name Crafts. Crafts are everything the AI makes. Project files are what the user adds, or asks the AI to add. Something can be both.
- **Done when:** a page, a document and a code file made by a model are all in Crafts, also when they were saved into a project. Every conversation of the project can open both.
- **Where:** `core/src/store/creations.rs` and `src/creations/` (the code keeps the older name), `core/src/files/`
- **Effort:** M

### 9. Projects without a main chat
- **Goal:** a project is a set of equal conversations. They share instructions, files and crafts, and can ask and tell each other things.
- **Needs:** 1, 6 and 8
- **Done when:** any conversation can start, ask and tell another one, old projects keep everything, and two conversations can't keep each other going without end.
- **Where:** `core/src/threads/`, `src/projects/`, `src/threads/`
- **Effort:** L

### 10. Watch it being built
- **Goal:** a Code / Preview switch in the side panel. The code is written before your eyes, and the preview follows when a part is ready.
- **Done when:** it works on PC and phone, and a half-written page never shows an error.
- **Where:** `src/panel/PageView.tsx`, `src/panel/ItemView.tsx`
- **Effort:** M

### 11. A first start that leads to a first answer
- **Goal:** when no model is found, offer clear ways to get one: a simple app, a fast app, or an online service with a key.
- **Done when:** someone new gets a first answer on a clean PC, using only what the app shows. This comes before friends are invited.
- **Where:** `src/chat/ModelMenu.tsx`, `src/settings/Sources.tsx`
- **Effort:** S

### 12. Word, Excel and PowerPoint in chat
- **Goal:** read the words and tables of `.docx`, `.xlsx` and `.pptx` files, like a PDF today.
- **How:**
  - Read the files on the PC. Nothing is sent to a service for it.
  - They are zip files, so use the zip reader and the limits that are there already.
  - Pictures, macros and old formats such as `.doc` are not part of this step. Say clearly when a file can't be read.
- **Done when:** all three can be added on PC and phone, long ones say what was left out, and a damaged or locked file gives a clear message.
- **Where:** `src/chat/decode.ts`, `src/chat/files.ts`, `src/chat/zip.ts`
- **Effort:** M

### 12b. Repairs for step 12
- **Goal:** what the model reads is what the user sees in Excel and Word. Found while reviewing #95 with files from openpyxl, python-docx, python-pptx and LibreOffice.
- **Must be repaired:**
  1. **Dates in Excel come out as numbers.** 14 July 2026 reaches the model as `46217`. Use the number format of the cell (`xl/styles.xml`), also for times, for the 1904 date system and for formats the user made. Show 25% as 25%.
  2. **A workbook with a chart on its own sheet is called damaged.** Pass over chart sheets and read the others.
  3. **A long sheet is refused.** 6,000 rows with 10 columns end in "too large" and nothing is added. Read the first part and say what was left out. Keep the limits that protect against harmful zips.
- **Repair too, they are small:**
  4. A paragraph with tab stops begins with extra tabs, because `w:tabs` in `w:pPr` is read as text.
  5. Find the main part through `_rels/.rels`. A Word file whose main part is `word/document2.xml` is valid, but is called damaged.
  6. Say in the side panel that headers, footers, footnotes and speaker notes are left out.
- **Done when:** a test covers each point, and the tests of #95 still pass unchanged, except where they fix the behaviour described here.
- **Where:** `src/chat/office.ts`, `src/chat/zip.ts`, `src/text/panel.ts`, `screens/office.spec.ts`
- **Effort:** S
- **Left for later:** a workbook with very much different text (more than 2 MB of `sharedStrings.xml`) is still refused as "too large".

### 13. Import an export
- **Goal:** load the export file into a new Prometheus.
- **Needs:** 1
- **Done when:** export, clean PC, import gives the same chats, projects, memory and skills, and nothing is doubled.
- **Where:** `core/src/export.rs`
- **Effort:** L

### 14. Online answers that survive trouble
- **Goal:** try again by itself when a service is busy or the line drops before the first word. Stop waiting after a long silence. Local models may think for long, so they need a longer limit or none.
- **Done when:** "busy" twice and then fine gives a normal answer, a silent service gives a clear message, Stop works while waiting, and no tool step runs twice.
- **Where:** `core/src/wire/openai.rs`, `core/src/wire/http.rs`, `core/src/chat/rounds.rs`
- **Effort:** M

### 15. Pictures for every online model that can see
- **Goal:** know more models that can see, and let the user say "this model can see pictures".
- **Done when:** a picture reaches Claude, Gemini, Pixtral and o3 on a direct connection, and the choice is remembered.
- **Where:** `core/src/models/online.rs`
- **Effort:** S

### 16. Say what is hidden
- **Goal:** say "200 shown, search for more" in long model lists, and explain why Ollama's cloud models are not listed.
- **Done when:** both places say it, and a test checks it.
- **Where:** `src/settings/PickModels.tsx`, `core/src/models/ollama.rs`
- **Effort:** S

### 17. Show costs
- **Goal:** show the price of an answer and of a chat when the service gives prices.
- **Done when:** the cost matches the service's own page, or the card says "price unknown".
- **Where:** `src/chat/UsageCard.tsx`
- **Effort:** M

## Big updates: not planned yet

Please don't start these. Lino wants to think them through first.

- **Games:** a better way of making them.
- **Connectors:** calendar, Notion, YouTube and others.
- **Phone app:** a real, independent one, with notices when an answer is ready.

## Later

| Step | Goal | Done when | Effort |
| --- | --- | --- | --- |
| 18. Claude and Gemini in the list | Pick them by name, like OpenAI. Needs 15 | Enter a key, see the models, and a chat works | S |
| 19. A second search service | Search goes on when the first is used up | The second one answers | M |
| 20. Signed installer | Windows shows who made the app. Needs a certificate | Windows names the maker | S |
| 21. Save documents as Word or PDF | One more choice when you save | The file opens well in Word and in a PDF reader | M |
| 22. Read scanned PDFs | Send the pages as pictures to models that can see. Needs 15 | You can ask about a scanned page | M |
| 23. A list of shortcuts | More keys, and a page that shows them | Every shortcut is listed in the app | S |
| 24. Drafts keep their files | Added files survive a restart | After a restart, the file is still there | M |
| 25. Start with Windows | A switch in Settings | After signing in to Windows, the phone connects | S |
| 26. Safer instructions box | Text from step 7 that is not saved yet is kept, and very long text gives a clear message | Leaving Settings before saving loses nothing. Text that is too long for the model says so, and doesn't blame the question | S |
