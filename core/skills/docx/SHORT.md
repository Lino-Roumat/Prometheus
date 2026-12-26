Make, read and change Word documents (.docx) with Python and `python-docx`.

1. Check once: `python -c "import docx"`. If that fails: `python -m pip install python-docx` with internet. No Python on this PC? Tell the user they can get it from python.org, and stop.
2. Write a small script, run it, and delete it afterwards.
- **New document**: use the real styles (`Title`, `Heading 1`, `List Bullet`, `List Number`), never "•" or empty paragraphs for space. Set the font and size once in `doc.styles['Normal']`. A4 is 21 × 29.7 cm. Tables get the style `Table Grid`, a bold first row and column widths that fit the page.
- **Read**: `for p in doc.paragraphs`, and `doc.tables` for tables. Text in headers is in `doc.sections[0].header`.
- **Change**: open it, change only what was asked, and save it under a new name. A sentence is often split into several runs: change the words in `run.text` so that bold and colour stay. Never set `paragraph.text` where the look matters.
3. Open the result again with a script, and print its headings and the changed parts. Compare them with what was asked.
4. Say where the file is and what is in it. You can't see how it looks, so say that the user should look at it once in Word.
