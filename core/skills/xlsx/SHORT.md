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
hours = {'Ann': [5, 7], 'Bo': [6, 4]}
ws.append(['Name', 'May', 'June', 'Total'])
for n, (name, h) in enumerate(hours.items(), 2):
    ws.append([name, *h, f'=SUM(B{n}:C{n})'])
ws.append(['Total', '=SUM(B2:B3)', '=SUM(C2:C3)', '=SUM(D2:D3)'])
for cell in ws[1] + ws[ws.max_row]:
    cell.font = Font(bold=True)
ws.freeze_panes = 'A2'
ws.column_dimensions['A'].width = 18
wb.save('hours.xlsx')
for row in openpyxl.load_workbook('hours.xlsx').active.iter_rows(values_only=True):
    print(row)
print('All together:', sum(map(sum, hours.values())))
```

- What the user gives you stands there as a number: `5`. Only what is worked out of it is a formula, so that it goes on counting: `=SUM(B2:B3)`.
- A formula never points at its own cell. A total in row 5 adds up rows 2 to 4.
- English names with commas: SUM, SUMIFS, INDEX, MATCH, IF, ROUND.
- Numbers are numbers and dates are dates, never text. Give them a look: `cell.number_format = '#,##0.00'`, `'0.0%'` or `'yyyy-mm-dd'`.
- Change a file: load it, touch only what was asked, and save it under a new name. Never save a file opened with `data_only=True`: its formulas would be gone.
