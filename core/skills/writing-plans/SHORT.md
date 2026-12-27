Write a plan that somebody who has never seen this project can follow without asking. Write the plan, not the work itself.

1. Read what is wanted, and the files it touches. If it is really several projects, say so and plan the first.
2. Decide what only you can decide: which files, which names, which exact values, and which tests prove each task.
3. Write the plan in this form:
   - **Goal** in one sentence. **How** in two or three. **Rules** that hold everywhere, such as versions and wording, with exact values.
   - **Watch out for**: up to five inputs or situations nobody mentioned that would break it, each with what should happen.
   - **Task 1, 2, 3 …**: each one small, and working on its own at the end. Give for each the files to make or change, what it needs from earlier tasks and what later ones use from it, and its steps: write the test that fails, see it fail, write the code, see it pass, commit.
4. Each step says one clear thing to do. Give names, inputs, results and the command to run. Write no whole programs, and never "handle errors" or "add tests" without saying which.
5. Check it against what was wanted: is every wish in a task, and is every name the same everywhere? Repair it.
6. Save it as `docs/plans/<name>.md`, say in three sentences what it will do, and ask if the user wants to change something before you begin.
