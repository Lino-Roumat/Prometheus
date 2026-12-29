// Draws a page that is still being written. It runs alone in the seal, and the screen sends it all there is so far, see
// Drawn.tsx. Only what is new is put in, so nothing blinks and what moves goes on moving. Nothing of the page runs.
(() => {
  /** What came from the page. A library may add things of its own beside it. */
  const ours = new WeakSet()
  const all = (node, what) => {
    what(node)
    for (const child of node.childNodes) all(child, what)
  }
  const quiet = (node) => {
    for (const { name } of [...(node.attributes ?? [])]) if (/^on/i.test(name)) node.removeAttribute(name)
  }
  const written = (node) => [...(node.attributes ?? [])].map(({ name, value }) => `${name}=${value}`).join('\n')

  const become = (now, next) => {
    const there = [...now.childNodes].filter((n) => ours.has(n))
    const wanted = [...next.childNodes]
    wanted.forEach((want, n) => {
      const has = there[n]
      if (has && has.nodeName === want.nodeName && written(has) === written(want)) {
        if (want.nodeType !== Node.ELEMENT_NODE) {
          if (has.data !== want.data) has.data = want.data
        } else become(has, want)
        return
      }
      const fresh = document.importNode(want, true)
      all(fresh, (node) => ours.add(node))
      if (has) has.replaceWith(fresh)
      else now.append(fresh)
    })
    there.slice(wanted.length).forEach((n) => n.remove())
  }
  const wear = (now, next) => {
    for (const { name } of [...now.attributes]) if (!next.hasAttribute(name)) now.removeAttribute(name)
    for (const { name, value } of [...next.attributes]) if (now.getAttribute(name) !== value) now.setAttribute(name, value)
  }

  // it goes along with what is written, until the person looks around
  let follows = true
  for (const name of ['wheel', 'touchmove', 'pointerdown', 'keydown']) addEventListener(name, () => { follows = false }, { passive: true })

  addEventListener('message', (e) => {
    if (e.source !== parent || typeof e.data?.half !== 'string') return
    const next = new DOMParser().parseFromString(e.data.half, 'text/html')
    all(next, quiet)
    wear(document.documentElement, next.documentElement)
    wear(document.body, next.body)
    become(document.head, next.head)
    become(document.body, next.body)
    if (follows) scrollTo(0, document.documentElement.scrollHeight)
  })
})()
