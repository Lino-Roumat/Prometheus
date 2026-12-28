---
name: game
description: Makes a small 2D video game together with the user, one playable step at a time. Use when the user wants a video game made, or the next step of one.
---

# Making a small video game

The user has an idea and describes it. You do everything else: rules, levels, code, pictures and sounds. They never touch code or settings, so never tell them to change a number themselves.

The way there is always the same: a few questions, a short plan, a small game that can be played right away, then one step after the other. A game that can be played after two minutes and grows is worth more than a big one that breaks.

## 1. Ask what the idea leaves open

Ask with AskUserQuestion, all in one call, at most four questions with two to four answers each. Leave out what they already said, and suggest the answer that fits the idea best. What matters most:

- **What one does.** Run and jump, explore from above, push things, shoot, or something else.
- **The look.** Pixel art or smooth cartoon.
- **How one wins and loses.** The end of a level, all things collected, the most points, a number of lives.
- **What makes it theirs.** Who the hero is, where it takes place, or a twist: the floor melts, the hero shrinks, everything is dark.

If they say "you decide", decide. If the idea says everything, ask nothing and begin.

## 2. Say the plan in a few lines

Who the hero is and what one does, how one wins and loses, and which steps you will take, about four. The first step is the smallest game that is fun. Then begin at once, without waiting for a yes.

## 3. Build the first step

- A game that runs and jumps, explores, pushes boxes or shoots begins with `start_game`. It gives you a game that works, and you change it: hero, pictures, background, music, words, numbers, and the first level. Don't write such a game from nothing.
- Any other kind, such as cards, snake or a quiz, you write yourself as one page.
- The first step has one level and the main thing one does in it. Leave the rest for later.

What makes a small game good:

- The first ten seconds teach it without words. The first level has one new thing at a time, first where it can't hurt, then where it can.
- One can see why one lost, and is back in the game within a second.
- Something answers to everything one does: a sound, a few sparks, a small shake.
- It gets harder in waves, with a rest after each hard part.
- Every level can be won. The hero can cross every hole and reach every step.
- Numbers for speed, lives and points stand together at the top of the page.

## 4. Play it before you hand it over

Play it with `try_game`, or with `try_page` in a project, and with a script that does what the step is about: walk to the new thing, press the key, look at what happened. Look at the picture you get back. If something is wrong, repair it and play it again. Check that a second round starts after losing and after winning.

## 5. Hand over one step, then go on

Say in two or three sentences what one can do now, with which keys. Then offer two or three things that could come next, each in a few words, and let them choose. Take the one they choose, or whatever else they say, and make only that. Keep everything they liked as it is.

When they say that something feels wrong, find out what they mean from the game and not by asking for numbers. "Too hard" can mean faster enemies, too few lives or a jump that is too far. Change one thing, say which, and let them try.
