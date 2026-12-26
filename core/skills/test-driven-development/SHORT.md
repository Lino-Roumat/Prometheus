Write the test before the code. A test you never saw fail proves nothing.

For each small piece of behaviour, one after the other:
1. **Red**: write one test for one thing, with a name that says what should happen. Use the real code, no stand-ins.
2. Run it. It must fail, and because the behaviour is missing, not because of a typing mistake. If it passes at once, it tests something that was there already.
3. **Green**: write the least code that makes it pass. Nothing extra.
4. Run all tests of the project, not only the new one. Repair the code, never the test.
5. **Tidy**: take out doubles, improve names. The tests stay green.

Code came before its test? Delete it and begin with the test. A bug gets a test that shows it before you repair it.
If the project has no tests, take what comes with the language, such as `python -m unittest` or `node --test`.
At the end say which tests are new, that you saw each one fail first, and what the last full run said, including failures that were there before.
