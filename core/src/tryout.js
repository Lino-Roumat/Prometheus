// Presses what there is to press, as somebody would who wants to know whether the page works, or plays it as a model
// says. Only when the app asks for it, see src/panel/tryOut.ts. What goes wrong is told by preview.js, like always.
(() => {
  const app = parent
  const MOST = 25
  /** Pages with more on them are cut. */
  const SEEN = 2000
  const RETURNED = 4000
  const KEYS = [['Enter', 'Enter', 13], [' ', 'Space', 32], ['ArrowLeft', 'ArrowLeft', 37], ['ArrowUp', 'ArrowUp', 38], ['ArrowRight', 'ArrowRight', 39], ['ArrowDown', 'ArrowDown', 40], ['w', 'KeyW', 87], ['a', 'KeyA', 65], ['s', 'KeyS', 83], ['d', 'KeyD', 68], ['r', 'KeyR', 82]]
  const OTHERS = { Escape: 27, Tab: 9, Backspace: 8, Delete: 46, Shift: 16, Control: 17 }
  const all = (what) => [...document.querySelectorAll(what)].slice(0, MOST)
  const wait = (ms) => new Promise((go) => window.setTimeout(go, ms))

  /** A window that is not in view draws nothing and counts time in whole seconds, so there a worker beats the time. */
  __prometheus.clock = () => {
    const waiting = new Map()
    let last = 0
    const beat = new Worker(URL.createObjectURL(new Blob(['setInterval(() => postMessage(0), 16)'])))
    beat.onmessage = () => {
      const now = performance.now()
      for (const [id, w] of [...waiting]) {
        if (w.at > now || !waiting.has(id)) continue
        if (w.every === null) waiting.delete(id)
        else w.at = now + w.every
        try { w.run(now) } catch (e) { reportError(e) }
      }
    }
    const later = (run, ms, every = null) => (waiting.set(++last, { run, at: performance.now() + Math.max(0, Number(ms) || 0), every }), last)
    const call = (what, more) => (typeof what === 'function' ? () => what(...more) : () => (0, eval)(String(what)))
    window.setTimeout = (what, ms, ...more) => later(call(what, more), ms)
    window.setInterval = (what, ms, ...more) => later(call(what, more), ms, Math.max(4, Number(ms) || 0))
    window.requestAnimationFrame = (what) => later(what, 0)
    window.clearTimeout = window.clearInterval = window.cancelAnimationFrame = (id) => void waiting.delete(id)
  }

  function key(name, kind) {
    const known = KEYS.find(([k, code]) => k === name || code === name)
    const letter = String(name)
    const [k, code, keyCode] = known ?? [letter, /^[a-z]$/i.test(letter) ? `Key${letter.toUpperCase()}` : /^\d$/.test(letter) ? `Digit${letter}` : letter, OTHERS[letter] ?? letter.toUpperCase().charCodeAt(0)]
    const to = document.activeElement ?? document.body ?? document
    to.dispatchEvent(new KeyboardEvent(kind, { key: k, code, keyCode, which: keyCode, bubbles: true, cancelable: true }))
  }

  function touch(what, x, y) {
    const where = { clientX: x, clientY: y, bubbles: true, cancelable: true }
    for (const name of ['pointerdown', 'mousedown', 'pointermove', 'mousemove', 'pointerup', 'mouseup', 'click']) what.dispatchEvent(new (name.startsWith('pointer') ? PointerEvent : MouseEvent)(name, where))
  }

  function press() {
    for (const f of all('input:not([type]), input[type=text], input[type=search], input[type=number], textarea')) {
      if (f.value || f.readOnly || f.disabled) continue
      f.value = f.type === 'number' ? '3' : 'Test'
      for (const name of ['input', 'change']) f.dispatchEvent(new Event(name, { bubbles: true }))
    }
    for (const b of all('button, input[type=button], input[type=submit], input[type=checkbox], input[type=radio], summary, [onclick], [role=button], a[href^="#"]')) if (b.isConnected) b.click?.()
    for (const c of all('canvas')) {
      const at = c.getBoundingClientRect()
      touch(c, at.x + at.width / 2, at.y + at.height / 2)
    }
    for (const [name] of KEYS) for (const kind of ['keydown', 'keyup']) key(name, kind)
  }

  const seen = (e) => e.checkVisibility({ opacityProperty: true, visibilityProperty: true })
  const BEGINS = /\b(?:start|play|begin|new (?:game|run)|continue|enter|embark)\b/i
  const NOT_NOW = /\b(?:sound|music|mute|settings?|options|help|how to|credits|load|scores?|pause|sliders?)\b/i
  /** The words of `to_play` in core/src/eyes/games.rs. */
  const SURE = [/\bgame ?over\b/i, /\bplay ?again\b|\b(?:new|restart) ?(?:game|run)\b/i, /\b(?:end|your|next|enemy) ?turn\b|'s turn\b/i, /\b(?:draw|discard) ?pile\b/i, /\benem(?:y|ies)/i, /\bhigh ?score\b/i, /\byou (?:win|won|lose|lost|died)\b/i]
  const MAYBE = [/\bplayers?\b/i, /\bscore\b/i, /\blives\b/i, /\blevel ?up\b/i, /\bdungeon\b/i, /\bdeck\b/i, /\bboss\b/i, /\bmonsters?\b/i, /\b(?:max ?)?hp\b/i, /\bmoves\b/i, /\b(?:victory|defeat)\b/i, /\b(?:wins|draw)!/i, /\bopponent\b/i]
  /** Cards, noughts and crosses: nothing is drawn, and no key does anything. */
  function ofButtons(words) {
    const said = (list) => list.filter((w) => w.test(words)).length
    return said(SURE) > 0 && said(SURE) + said(MAYBE) > 1 && all('button, [role=button], [onclick], input[type=button]').some(seen)
  }
  /** Whether the page is a game, as far as that can be said from the outside. A chart is none, and neither is a form. */
  function isGame() {
    const words = document.body?.innerText ?? ''
    const [draws, speaks] = [drawings().some(seen), /\b(?:score|high ?score|game ?over|enem(?:y|ies)|dungeon|player|lives|hp)\b/i.test(words)]
    const keys = __prometheus.keys?.() || [window, document, document.body].some((e) => e?.onkeydown || e?.onkeyup || e?.onkeypress)
    return ['GameMap', 'GameTurns', 'GameFight', 'GameDeck', 'GameItems', 'GameStory'].some(name => window[name]) || ofButtons(words) || __prometheus.games.length > 0 || [draws, speaks, keys].filter(Boolean).length > 1
  }

  /** Begins a game as somebody would: the buttons that lead into it, a click on it, and the usual keys. */
  async function start() {
    for (const f of all('input:not([type]), input[type=text]')) if (!f.value) f.value = 'Hero'
    const pressed = new Set()
    for (let n = 0; n < 3; n++) {
      const left = all('button, input[type=button], [role=button], [onclick]').filter((b) => !b.disabled && !pressed.has(b) && seen(b) && !NOT_NOW.test(b.innerText || b.value || ''))
      const next = left.find((b) => BEGINS.test(b.innerText || b.value || '')) ?? (n === 0 || pressed.size ? left[0] : undefined)
      if (!next) break
      pressed.add(next)
      next.click?.()
      await wait(250)
    }
    if (pressed.size) return
    for (const c of drawings().filter(seen)) {
      const at = c.getBoundingClientRect()
      touch(c, at.x + at.width / 2, at.y + at.height / 2)
    }
    for (const name of ['Enter', ' ']) {
      key(name, 'keydown')
      await wait(60)
      key(name, 'keyup')
    }
  }

  /** Plays for a moment, with keys held as a person holds them. */
  async function hold() {
    for (const [names, ms] of [[['ArrowRight', 'd'], 700], [[' '], 120], [['ArrowRight', 'd', 'ArrowUp', 'w'], 400], [['ArrowDown', 's'], 400], [['ArrowLeft', 'a'], 300]]) {
      for (const name of names) key(name, 'keydown')
      await wait(ms)
      for (const name of names) key(name, 'keyup')
      await wait(60)
    }
  }

  const drawings = () => all('canvas').filter((c) => c.width && c.height)
  /** None for one that draws in another way, which can't be looked at from here. */
  const pictures = () => drawings().map((c) => (c.getContext('2d') ? c.toDataURL() : null))
  const changed = (before) => pictures().some((p, n) => p !== before[n])

  /** The drawings before the script pressed its first key, and whether they moved after it. */
  let atKey = null
  let moved = false
  /** Small models forget something for the second round of a game, and call it done when it looks as in the beginning.
      So when a game moved and now stands still, there must be a key or a button that moves it again. */
  async function stands() {
    for (let n = 0; n < 2; n++) {
      const before = pictures()
      press()
      await wait(700)
      if (changed(before)) return false
    }
    return true
  }

  /** What a model's script can use, besides everything in the page. */
  const HELP = {
    wait: async (ms) => {
      await wait(ms)
      if (atKey && !moved) moved = changed(atKey)
    },
    press: async (name, ms = 60) => {
      atKey ??= pictures()
      key(name, 'keydown')
      await wait(ms)
      key(name, 'keyup')
      await wait(20)
    },
    click: async (what, x, y) => {
      const found = __prometheus.find(what)
      if (!found) throw new Error(`Nothing on the page fits ${what}`)
      const at = found.getBoundingClientRect()
      if (found.matches('canvas') || x !== undefined) touch(found, at.x + (x ?? at.width / 2), at.y + (y ?? at.height / 2))
      else found.click?.()
      await wait(50)
    },
  }
  const written = (v) => {
    if (v === undefined) return null
    if (typeof v === 'string') return v
    try { return JSON.stringify(v) ?? String(v) } catch { return String(v) }
  }
  async function play(script) {
    const said = []
    const log = (...words) => void said.push(words.map(written).join(' '))
    const help = { ...HELP, ...__prometheus.prove }
    const names = [...Object.keys(help), 'console']
    const Script = Object.getPrototypeOf(async () => {}).constructor
    try {
      const back = await new Script(...names, script)(...Object.values(help), { ...console, log, info: log, warn: log, error: log })
      const returned = [...said, ...[written(back)].filter((w) => w !== null)].join('\n')
      return { returned: (returned || 'nothing').slice(0, RETURNED) }
    } catch (e) {
      return { broke: String(e?.message ?? e).slice(0, 400) }
    }
  }

  let frames = 0
  const count = () => void (++frames < 10 && window.requestAnimationFrame(count))

  /** Nothing at all is there, or every drawing is empty. */
  function empty() {
    const body = document.body
    if (!body || (!body.innerText.trim() && !body.querySelector('canvas, svg, img, video, input, button, select, textarea'))) return true
    // a window that is not in view draws nothing, and then an empty drawing means nothing
    if (frames < 10 || !drawings().length || body.innerText.trim().length > 200) return false
    return drawings().every((c) => c.getContext('2d') && c.toDataURL() === Object.assign(document.createElement('canvas'), { width: c.width, height: c.height }).toDataURL())
  }

  /** Whether the drawings change within a moment. Null when that can't be said. */
  async function moves() {
    const before = pictures()
    if (frames < 10 || !before.some(Boolean)) return null
    await wait(700)
    return changed(before)
  }

  addEventListener('message', async (e) => {
    const said = e.source === app && e.data?.prometheus
    if (!said) return
    const answer = (what) => app.postMessage({ creation: { pressed: true, ...what } }, '*')
    if (!frames && (said.press || said.play || said.start)) count()
    if (said.start === true) {
      const game = isGame()
      try { if (game) await start() } finally { answer({ game }) }
    }
    if (said.hold === true) {
      try { await hold() } finally { answer({}) }
    }
    if (said.shoot === true) answer({ shot: await __prometheus.shoot() })
    if (said.press === true) {
      try { press() } finally { answer({}) }
    }
    if (typeof said.play === 'string') answer({ ...await play(said.play), game: isGame() })
    if (said.look === true) {
      let found = {}
      try {
        found = { empty: empty(), moves: await moves(), seen: [document.title, document.body?.innerText.trim()].filter(Boolean).join('\n').slice(0, SEEN) }
        if (moved && found.moves === false) found.stands = await stands()
      } finally {
        answer(found)
      }
    }
  }, true)
})()
