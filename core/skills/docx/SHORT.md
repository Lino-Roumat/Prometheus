Make, read and change Word documents (.docx) with Python and `python-docx`.

1. Write one script, `make.py`, straight into the project's folder. It makes the file, opens it again and prints what is in it, as in the example.
2. Run it: `python make.py`. It says "No module named 'docx'"? Then `python -m pip install python-docx` with internet, and run it again. No Python on this PC? Tell the user they can get it from python.org, and stop.
3. Compare what it printed with what was asked. If something is wrong, change the script and run it again.
4. Delete the script. Say where the file is and what is in it. You can't see how it looks, so say that the user should look at it once in Word.

Example, a note for a garden day. Take over how it is made, not its words:
```python
import docx
from docx.shared import Pt
doc = docx.Document()
doc.styles['Normal'].font.name = 'Calibri'
doc.styles['Normal'].font.size = Pt(11)
doc.add_heading('Garden day', 0)
doc.add_paragraph('Saturday 3 May, 10:00, behind the school.')
doc.add_heading('Please bring', 1)
for thing in ['Gloves', 'A spade']:
    doc.add_paragraph(thing, style='List Bullet')
doc.save('garden.docx')
for p in docx.Document('garden.docx').paragraphs:
    print(p.style.name, '|', p.text)
```

- Titles are always `add_heading`, lists always `List Bullet` or `List Number`. Never write "1." or "•" yourself, and never make a title out of bold text.
- A table: `t = doc.add_table(rows=1, cols=3, style='Table Grid')`, then `t.rows[0].cells[0].text = '…'` and `t.add_row()`.
- Read: `doc.paragraphs`, and `doc.tables` for tables.
- Change a file: open it, change only what was asked, and save it under a new name. Change `run.text`, not `paragraph.text`, so that bold and colour stay.
