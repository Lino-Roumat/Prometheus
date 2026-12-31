// Measures in a picture of a game what nobody could play with. It is true for every model, and only a very large one can
// judge a picture itself, see mod.rs. Each rule here was tried on good and bad games: better one too few than one that
// sends a model off to repair what is fine.
(() => {
  /** The parts of the page that count as a game are at least this large, as a part of the window. */
  const TINY = 0.03
  /** So much of it may be outside of the window. */
  const OUTSIDE = 0.12
  /** Colours nearer to each other than this can't be told apart. The rules for the web ask for 4.5. */
  const APART = 1.35
  /** A figure is seen when so much of it has another colour than what is around it. Good ones had 0.41 and more, hidden
      ones 0.21 and less. */
  const FIGURE = 0.26
  const MOST = 3

  const all = (what) => [...document.querySelectorAll(what)]
  const shown = (e) => e.checkVisibility({ opacityProperty: true, visibilityProperty: true })
  /** How bright a pixel is for an eye, from 0 to 1. */
  const light = (r, g, b) => [r, g, b].reduce((sum, c, n) => sum + [0.2126, 0.7152, 0.0722][n] * (c <= 10 ? c / 3294 : ((c / 255 + 0.055) / 1.055) ** 2.4), 0)
  const short = (words) => words.trim().replace(/\s+/g, ' ').slice(0, 60)

  /** Something of it hides what is behind. */
  const covers = (e) => {
    const how = getComputedStyle(e)
    if (!e.checkVisibility({ opacityProperty: true, visibilityProperty: true })) return false
    return e.matches('canvas, img, video, svg') || how.backgroundImage !== 'none' || !/^(?:transparent|rgba\(.*, 0\))$/.test(how.backgroundColor) || how.backdropFilter !== 'none'
  }
  /** It can be seen there: it isn't scrolled out of its box, and nothing lies on top, such as the window that says the
      game is over. What is darker on purpose needs no repair. */
  function open(e, { left, top, right, bottom } = e.getBoundingClientRect()) {
    const spots = [[0.5, 0.5], [0.15, 0.2], [0.85, 0.2], [0.15, 0.8], [0.85, 0.8]].map(([x, y]) => [left + (right - left) * x, top + (bottom - top) * y])
    const free = spots.filter(([x, y]) => {
      const pile = document.elementsFromPoint(x, y)
      const at = pile.findIndex((o) => o === e || e.contains(o))
      return at >= 0 && !pile.slice(0, at).some(covers)
    })
    return free.length > spots.length / 2
  }

  /** The pixels there, or null when that is outside of the picture. */
  function part({ out, pen, by }, { left, top, right, bottom }, less = 0) {
    const [x, y] = [Math.max(0, Math.floor(left * by) + less), Math.max(0, Math.floor(top * by) + less)]
    const [w, h] = [Math.min(out.width, Math.ceil(right * by) - less) - x, Math.min(out.height, Math.ceil(bottom * by) - less) - y]
    return w > 1 && h > 1 ? pen.getImageData(x, y, w, h).data : null
  }

  /** The colour most of these pixels have, and how many have it. Nearly the same colours count as one. */
  function most(pixels) {
    const counts = new Map()
    for (let i = 0; i < pixels.length; i += 4) {
      const colour = (pixels[i] >> 4) * 256 + (pixels[i + 1] >> 4) * 16 + (pixels[i + 2] >> 4)
      counts.set(colour, (counts.get(colour) ?? 0) + 1)
    }
    const [colour, count] = [...counts].sort((a, b) => b[1] - a[1])[0]
    return { colour: [(colour >> 8) * 16 + 8, ((colour >> 4) & 15) * 16 + 8, (colour & 15) * 16 + 8], share: count / (pixels.length / 4) }
  }
  const unlike = (pixels, [r, g, b]) => {
    let n = 0
    for (let i = 0; i < pixels.length; i += 4) n += Math.abs(pixels[i] - r) + Math.abs(pixels[i + 1] - g) + Math.abs(pixels[i + 2] - b) > 60
    return n / (pixels.length / 4)
  }

  function size(now) {
    const found = []
    const [game] = all('canvas').filter(shown).map((c) => c.getBoundingClientRect()).sort((a, b) => b.width * b.height - a.width * a.height)
    if (!game) return found
    const { width, height, right, bottom, left, top } = game
    const large = `${Math.round(width)} by ${Math.round(height)} pixels`
    if (width * height < innerWidth * innerHeight * TINY) found.push(`The game is only ${large} large on the page, so nobody can play it. Make it fill most of the window.`)
    const out = Math.max((right - innerWidth) / width, -left / width, (bottom - innerHeight) / height, -top / height)
    // or the person can scroll to the rest
    const fixed = [document.documentElement, document.body].some((e) => /hidden|clip/.test(getComputedStyle(e).overflow))
    if (fixed && out > OUTSIDE) found.push(`The game is ${large} large and doesn't fit in a window of ${innerWidth} by ${innerHeight}, so ${Math.round(out * 100)}% of it can't be seen. Make it fit the window.`)
    // its edge has the colours of both sides
    const pixels = part(now, game, 2)
    if (pixels && most(pixels).share > 0.9995) found.push('The game is empty: all of it has one colour, and no figure can be seen.')
    return found
  }

  function words(now) {
    const found = []
    const own = (e) => [...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim().length > 1)
    for (const e of all('h1, h2, h3, p, span, b, strong, div, button, label, li, td, small').filter((e) => own(e) && shown(e) && open(e)).slice(0, 60)) {
      const pixels = part(now, e.getBoundingClientRect())
      if (!pixels || pixels.length < 400) continue
      let [dark, bright] = [1, 0]
      for (let i = 0; i < pixels.length; i += 4) {
        const l = light(pixels[i], pixels[i + 1], pixels[i + 2])
        dark = Math.min(dark, l)
        bright = Math.max(bright, l)
      }
      if ((bright + 0.05) / (dark + 0.05) < APART) found.push(`The words "${short(e.textContent)}" can't be read, because they have nearly the same colour as what is behind them.`)
    }
    return found
  }

  /** What a script writes when a value is missing. Nobody means these words. */
  function slips() {
    const own = (e) => [...e.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join(' ')
    const e = all('body *:not(script, style, code, pre, textarea)').find((e) => /(?:^|[\s:+/(])(?:undefined|NaN|\[object \w+\])(?:$|[\s:%/).,!])/.test(own(e)) && shown(e) && open(e))
    return e ? [`It says "${short(own(e))}", because a value is missing there.`] : []
  }

  /** The figures of a game made with Phaser, where we know what they are: all of the game kit, and else only the one
      the camera follows. */
  function figures(now) {
    const found = new Map()
    for (const game of __prometheus.games) for (const scene of game.scene.getScenes(true)) {
      const camera = scene.cameras.main
      const at = game.canvas.getBoundingClientRect()
      const by = at.width / game.scale.width
      for (const o of scene.children.list) {
        const kit = o.piece && (o.name === 'hero' || o.piece.solid || (o.piece.is ?? o.name) === 'enemy')
        const hero = o.name === 'hero' || o === camera._follow
        if (!(kit || hero) || !o.visible || o.alpha < 0.9 || !o.getBounds) continue
        const b = o.getBounds()
        const [x, y] = [at.left + (b.x - camera.worldView.x) * camera.zoom * by, at.top + (b.y - camera.worldView.y) * camera.zoom * by]
        const [w, h] = [b.width * camera.zoom * by, b.height * camera.zoom * by]
        if (x < at.left || y < at.top || x + w > at.right || y + h > at.bottom || w < 8 || h < 8) continue
        const box = { left: x, top: y, right: x + w, bottom: y + h }
        if (!open(game.canvas, box)) continue
        // two rows above and beside it, but not below, where it stands on something
        const around = [{ ...box, top: y - 6, bottom: y - 1 }, { ...box, left: x - 6, right: x - 1, bottom: y + h / 2 }, { ...box, left: x + w + 1, right: x + w + 6, bottom: y + h / 2 }]
        const [inside, ...sides] = [box, ...around].map((where) => part(now, where, 0))
        const [first] = sides.filter(Boolean)
        if (!inside || !first) continue
        const behind = most(Uint8ClampedArray.from(sides.filter(Boolean).flatMap((s) => [...s]))).colour
        const name = o.piece?.solid ? 'wall' : hero ? 'hero' : o.name
        found.set(name, (found.get(name) ?? false) || unlike(inside, behind) > FIGURE)
      }
    }
    const say = (name) => (name === 'wall' ? 'The walls and platforms' : name === 'hero' ? 'The hero' : `The ${name}`)
    return [...found].filter(([, seen]) => !seen).map(([name]) => `${say(name)} can hardly be seen, because the colour is nearly the same as what is behind. Give it another look, or change the colour of the background.`)
  }

  __prometheus.measure = (now) => {
    // what lets clicks through has to be found as well
    const all = Object.assign(document.createElement('style'), { textContent: '* { pointer-events: auto !important }' })
    document.documentElement.append(all)
    try {
      return [...size(now), ...slips(), ...figures(now), ...words(now)].slice(0, MOST)
    } finally {
      all.remove()
    }
  }
})()
