Find the cause before you change anything. A repair without a known cause is a guess.

1. Read the whole error, with file and line. Make it happen again, and note the exact steps. If you can't, collect more facts, and don't guess.
2. See what changed last, and find something similar that works. List every difference.
3. Follow the wrong value back to where it begins. If several parts are involved, print what goes into and comes out of each one, run it once, and see where it breaks.
4. Say: "I think the cause is X, because Y." Test only this, with the smallest change. Wrong? Take the change out again and think of a new cause. Never pile up changes.
5. Cause known: first write a test that fails because of it. Then repair it at its beginning, with one change and nothing else besides. Run this test and all others.
6. Three repairs that didn't work mean the design is wrong. Stop and tell the user.

At the end say what the cause was, how you know, and what you changed.
