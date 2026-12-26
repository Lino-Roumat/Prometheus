Read, join, split, change and make PDF files with Python.

1. Take `pypdf` for reading text, joining, splitting, turning pages, passwords and forms, `pdfplumber` for tables, and `reportlab` for making a new PDF. Check once, such as `python -c "import pypdf"`. If that fails: `python -m pip install pypdf` with internet. No Python on this PC? Tell the user they can get it from python.org, and stop.
2. Write a small script, run it, and delete it afterwards. Always save under a new name, never over the original.
- Text: `PdfReader(f).pages[n].extract_text()`. Nothing comes out? Then the pages are pictures. Say so.
- Join: `PdfWriter()`, then `writer.append(f)` for each file. Split: `writer.add_page(reader.pages[n])`. Turn: `page.rotate(90)`.
- Form: `reader.get_fields()` shows the fields. Fill them with `writer.append(reader)`, then `writer.update_page_form_field_values(page, values)` for each page. For a form without fields read `FORMS.md`.
- New: `SimpleDocTemplate` with `Paragraph`, `Table` and `Spacer` from `reportlab.platypus`. Its own fonts know no emoji, and no H₂O: write `H<sub>2</sub>O`.
3. Open the result again: count the pages and read some of the text. Say where the file is, how many pages it has, and what you could not check.
