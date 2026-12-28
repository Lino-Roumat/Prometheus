// What goes wrong in a game is told like every other mistake of a page, so that Prometheus and the model hear of it.
const said = new Set()

export function trouble(words) {
  if (said.has(words)) return
  said.add(words)
  // out of the way of the game, which goes on
  setTimeout(() => {
    throw new Error(words)
  })
}
