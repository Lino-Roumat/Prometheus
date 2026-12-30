// The words of the page with everything models made. The code calls these creations, the person sees "Crafts".

export const creations = {
  title: 'Crafts',
  moreCrafts: 'Show more crafts',
  backTo: (project: string) => `Back to ${project}`,
  back: 'Back to your crafts',
  find: 'Find a craft',
  which: 'What to show',
  all: 'All',
  /** The same words in the plural as `panel.kinds`. */
  groups: { web: 'Apps and pages', diagram: 'Diagrams', document: 'Documents', code: 'Code' },
  empty: 'Nothing here yet',
  emptyAbout: 'Ask any model for an app, a game, a chart, a diagram, a document or a code file. Everything it makes appears here.',
  none: 'Nothing here fits that.',
  start: 'Start a chat',
  looking: 'Looking through your chats',
  more: (name: string) => `Options for ${name}`,
  open: 'Open',
  toChat: 'Go to its chat',
  pin: 'Pin',
  unpin: 'Unpin',
  /** On one that was saved into a project as well. */
  inFiles: 'Project file',
  versions: (n: number) => (n > 1 ? `${n} versions` : ''),
}
