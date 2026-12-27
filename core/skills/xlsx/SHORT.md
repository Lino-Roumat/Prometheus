Make, read and change spreadsheets (.xlsx, .csv) with Python and `openpyxl`.

1. Write one script, `make.py`, straight into the project's folder. It makes the file, opens it again and prints what is in it, as in the example.
2. Run it: `python make.py`. It says "No module named 'openpyxl'"? Then `python -m pip install openpyxl` with internet, and run it again. No Python on this PC? Tell the user they can get it from python.org, and stop.
3. Compare what it printed with what was asked. If something is wrong, change the script and run it again.
4. Delete the script. Say where the file is, what is in it, and the most important results as numbers. Work those out in the script, because a formula has no result before Excel opens the file.

Example, hours of two people. Take over how it is made, not its words:
```python
import openpyxl
from openpyxl.styles import Font
wb = openpyxl.Workbook()
ws = wb.active
rows = [
    ['Name', 'May', 'June', 'Total'],
    ['Ann', 5, 7, '=SUM(B2:C2)'],
    ['Bo', 6, 4, '=SUM(B3:C3)'],
    ['Total', '=SUM(B2:B3)', '=SUM(C2:C3)', '=SUM(D2:D3)'],
]
for row in rows:
    ws.append(row)
for cell in ws[1] + ws[ws.max_row]:
    cell.font = Font(bold=True)
ws.freeze_panes = 'A2'
ws.column_dimensions['A'].width = 18
wb.save('hours.xlsx')
for row in openpyxl.load_workbook('hours.xlsx').active.iter_rows(values_only=True):
    print(row)
print('All together:', 5 + 7 + 6 + 4)
```

- Row 1 has the names, so the first numbers stand in row 2. Write each formula out, and check its letters and rows: column A is the first, and a total never counts its own row or column.
- What the user gives you is a number: `5`. What comes out of it is a formula, so that it goes on counting: `=SUM(B2:B3)`. English names with commas: SUM, SUMIFS, INDEX, MATCH, IF, ROUND.
- Many rows? Then write them in a loop, with the row in the formula: `f'=SUM(B{n}:C{n})'`.
- Numbers are numbers and dates are dates, never text. Give them a look: `cell.number_format = '#,##0.00'`, `'0.0%'` or `'yyyy-mm-dd'`.
- Change a file: load it, touch only what was asked, and save it under a new name. Never save a file opened with `data_only=True`: its formulas would be gone.
