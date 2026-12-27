Make, read and change PowerPoint slides (.pptx) with Python and `python-pptx`.

1. Decide the story first: one message on each slide, said in its title. Few words. What the speaker says goes into the notes.
2. Write one script, `make.py`, straight into the project's folder. It makes the file, opens it again and prints it, as in the example.
3. Run it: `python make.py`. It says "No module named 'pptx'"? Then `python -m pip install python-pptx` with internet, and run it again. No Python on this PC? Tell the user they can get it from python.org, and stop.
4. Compare what it printed with what was asked. Then delete the script. You can't see the slides, so ask the user to look at them.

Example, two slides about sleep. Take over how it is made, not its words:
```python
from pptx import Presentation
from pptx.dml.color import RGBColor
from pptx.util import Inches, Pt
DARK, LIGHT, ACCENT = '1F2A44', 'F6F3EC', 'E07A3F'
prs = Presentation()
prs.slide_width, prs.slide_height = Inches(13.333), Inches(7.5)
def slide(ground, notes):
    s = prs.slides.add_slide(prs.slide_layouts[6])
    s.background.fill.solid()
    s.background.fill.fore_color.rgb = RGBColor.from_string(ground)
    s.notes_slide.notes_text_frame.text = notes
    return s
def write(s, words, x, y, w, size, color, bold=False):
    f = s.shapes.add_textbox(Inches(x), Inches(y), Inches(w), Inches(1)).text_frame
    f.word_wrap = True
    for n, line in enumerate(words.split('\n')):
        r = (f.paragraphs[0] if n == 0 else f.add_paragraph()).add_run()
        r.text, r.font.size, r.font.bold, r.font.color.rgb = line, Pt(size), bold, RGBColor.from_string(color)
s = slide(DARK, 'Ask who slept well last night.')
write(s, 'Sleep makes you strong', 0.8, 2.8, 11, 54, LIGHT, True)
s = slide(LIGHT, 'Your brain tidies up at night. That takes time.')
write(s, 'You need more than your parents', 0.8, 0.6, 11, 40, DARK, True)
write(s, '10 hours', 0.8, 2.6, 5, 88, ACCENT, True)
write(s, 'each night, at your age\nand 8 for a grown-up', 6.8, 3, 5.5, 24, DARK)
prs.save('sleep.pptx')
for n, s in enumerate(Presentation('sleep.pptx').slides, 1):
    print(n, [x.text_frame.text for x in s.shapes if x.has_text_frame], '|', s.notes_slide.notes_text_frame.text)
```

- Choose three colours that fit. Text is 18 points or more, half an inch from the edge.
- No layout twice in a row: a big number, two columns, a table (`add_table`), a chart (`add_chart`).
- Change a file: open it, change `run.text`, save it under a new name.
