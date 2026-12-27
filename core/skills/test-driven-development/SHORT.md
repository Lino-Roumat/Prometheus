Write the test before the code. A test you never saw fail proves nothing.

For each small piece of behaviour, in this order:
1. **Test**: add one new test for the new behaviour to the test file. Take in the new function at the top of that file, too. It doesn't exist yet, and that is right.
2. **See it fail**: run the tests. The new one must fail because the behaviour is missing. If all pass, your test isn't in the file, or it tests something that was there already.
3. **Code**: write the least code that makes it pass.
4. **See it pass**: run all tests of the project. Repair the code, never the test.
5. **Tidy**: take out doubles, improve names. The tests stay green.

For example, for "add double(n) to math.js":
1. `math.test.js` gets `const { add, double } = require('./math')` at its top, and at its end `test('doubles a number', () => { assert.strictEqual(double(2), 4) })`.
2. `node --test` says: double is not a function. Good.
3. `math.js` gets `function double(n) { return n * 2 }` and exports it.
4. `node --test` says: 2 of 2 pass.

Code came before its test? Take it out and begin with the test. A bug gets a test that shows it before you repair it.
If the project has no tests, take what comes with the language, such as `python -m unittest` or `node --test`.
At the end say which tests are new, that you saw each one fail first, and what the last full run said.
