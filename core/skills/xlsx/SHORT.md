Make, read and change spreadsheets (.xlsx, .csv) with Python and `openpyxl`.

1. Check once: `python -c "import openpyxl"`. If that fails: `python -m pip install openpyxl` with internet. No Python on this PC? Tell the user they can get it from python.org, and stop.
2. Write a small script, run it, and delete it afterwards.
- **Formulas, not results**: write `ws['B10'] = '=SUM(B2:B9)'`, so that it goes on counting. English function names with commas, and only old ones such as SUM, SUMIFS, INDEX, MATCH, IF, IFERROR, ROUND.
- Numbers are numbers and dates are dates, never text. Each gets a `number_format`, such as `'#,##0.00'`, `'0.0%'` or `'yyyy-mm-dd'`.
- First row bold and frozen (`ws.freeze_panes = 'A2'`), columns wide enough, one font. Values that somebody may change stand in cells of their own, with a name beside them.
- **Change a file**: load it, touch only what was asked, keep its look, and save it under a new name. Never save a file that was opened with `data_only=True`: its formulas would be gone.
3. Openpyxl doesn't calculate. Work out the most important results in Python too, and tell them to the user. Excel shows its own when the file is opened.
4. Load the result again, and check that every formula points at the right rows and none is empty. Say where the file is and what is in it.
