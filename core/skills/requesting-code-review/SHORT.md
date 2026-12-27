Look over finished work like a strict colleague who did not write it, before it goes further.

1. Read what was asked for. Then look at what changed: `git diff` and `git status`, or the files of this answer if there is no git. Read every changed file completely, not only the changed lines.
2. Go through it: does it do all that was asked, and nothing else? What happens with empty, huge or wrong input? Can it lose data or let somebody in? Are there tests, and do they test the real thing? Is it easy to understand?
3. Run the tests.
4. Write down what you find, each with file and line, what goes wrong, and how to repair it:
   - **Critical**: wrong results, lost data, not safe
   - **Important**: missing parts, missing tests, bad errors
   - **Small**: names, style
   Only what you can show in the code. Say also what is good.
5. End with one sentence: ready, ready after repairs, or not ready, and why.
6. If the user only wanted your view, stop here and change nothing. Otherwise repair what is critical and important, and run the tests again. Leave the small things to the user.
