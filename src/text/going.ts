// The words for what goes: a message the person deletes, and an answer that a new one takes the place of.

const rows = {
  one: { title: 'Delete this message?', about: 'Its answer goes too. This can’t be undone.', yes: 'Delete' },
  more: { title: 'Delete this message?', about: 'Its answer and everything that came after go too. This can’t be undone.', yes: 'Delete' },
  whole: { title: 'Delete the whole chat?', about: 'This is its first message, so everything in the chat goes with it. This can’t be undone.', yes: 'Delete' },
  again: { title: 'Write this answer again?', about: 'The new answer takes the place of this one.', yes: 'Try again' },
  againMore: { title: 'Write this answer again?', about: 'The new answer takes the place of this one and of everything that came after it.', yes: 'Try again' },
  edit: { title: 'Ask it in other words?', about: 'The new answer takes the place of the old one.', yes: 'Send' },
  editMore: { title: 'Ask it in other words?', about: 'The new answer takes the place of the old one and of everything that came after it.', yes: 'Send' },
  back: { title: 'Bring back the old answer?', about: 'The new one, which was not finished, goes.', yes: 'Bring it back' },
}

export type GoingKind = keyof typeof rows

export const going = {
  rows,
  remove: 'Delete message',
  changed: 'Also undo what changed in the files of the project',
  changedAbout: 'Otherwise they stay as they are now, and can’t be undone later.',
  resumeTitle: 'Continue without the old answer?',
  resumeAbout: 'Once you resume, the option to bring back the previous answer will disappear. Cancel to restore it first.',
  /** The button under an answer that Prometheus ended, and what it sends. */
  goOn: 'Go on',
  earlier: 'The new answer was not finished. The old one is still there.',
  bringBack: 'Bring back the old answer',
}
