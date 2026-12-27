Read, join, split, change and make PDF files with Python.

1. Write one script, `make.py`, straight into the project's folder. It makes the file, opens it again and prints what is in it, as in the example.
2. Run it: `python make.py`. It says "No module named 'pypdf'"? Then `python -m pip install pypdf` with internet, and run it again. No Python on this PC? Tell the user they can get it from python.org, and stop.
3. Compare what it printed with what was asked. If something is wrong, change the script and run it again.
4. Delete the script. Say where the file is, how many pages it has, and what you could not check.

Example, joining two files and reading page 2:
```python
from pypdf import PdfReader, PdfWriter
writer = PdfWriter()
for name in ['one.pdf', 'two.pdf']:
    writer.append(name)
writer.write('both.pdf')
pages = PdfReader('both.pdf').pages
print(len(pages), 'pages')
print('Page 2:', pages[1].extract_text())
```

- Always save under a new name, never over the original. `pages` counts from 0.
- No text comes out? Then the pages are pictures. Say so.
- Split: `writer.add_page(reader.pages[n])`. Turn: `page.rotate(90)`. Password: `writer.encrypt('…')`.
- Tables: `pdfplumber.open(f).pages[0].extract_table()`.
- Form: `reader.get_fields()` shows the fields. Fill them with `writer.append(reader)`, then `writer.update_page_form_field_values(page, values)` for each page. For a form without fields read `FORMS.md`.
- A new PDF, with `reportlab`: `SimpleDocTemplate('new.pdf').build([Paragraph('Title', styles['Title']), Paragraph('Text', styles['BodyText'])])` with `styles = getSampleStyleSheet()`. Its fonts know no emoji, and no H₂O: write `H<sub>2</sub>O`.
