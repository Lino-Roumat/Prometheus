Make, read and change PowerPoint slides (.pptx) with Python and `python-pptx`.

1. Check once: `python -c "import pptx"`. If that fails: `python -m pip install python-pptx` with internet. No Python on this PC? Tell the user they can get it from python.org, and stop.
2. Decide the story first: one message on each slide, said in its title. Two minutes of talk for one slide. Few words, because the speaker says the rest: put that into the notes (`slide.notes_slide.notes_text_frame.text`).
3. Write one script that makes all of it. Set `prs.slide_width = Inches(13.333)` and `prs.slide_height = Inches(7.5)`. Use the empty layout (`prs.slide_layouts[6]`) and a few small functions of your own, for a title, a text and a big number.
- Choose one strong colour that fits the subject, one light one, and one for accents. Dark first and last slide, light ones between.
- Titles 36 to 44 points and bold, text 16 or more, everything at least half an inch from the edge. Text is left, not centred.
- Each slide shows something: a big number, two columns, a table, a real chart (`add_chart`), a picture. Not the same layout twice in a row. No line under the title.
- `word_wrap = True` for each text, and boxes big enough: a line of 18 points holds about 60 letters over 6 inches.
4. Change a file: open it, change `run.text` so that the look stays, and save it under a new name.
5. Open the result again, print the text of every slide, and check it. You can't see the slides, so say that the user should look through them once.
