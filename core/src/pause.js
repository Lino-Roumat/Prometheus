// Holds a game still, so that the person can rest, or point at something in it. Everything that makes a page move
// stands still: its drawings, its timers, its clock, its sounds and its animations. Only a page that is a game gets
// this, see `isGame` in src/panel/game.ts. Runs before the page, and the app says when.
(() => {
  const app = parent
  const { performance, Date: Clock } = window
  const real = {
    now: performance.now.bind(performance), date: Clock.now, frame: window.requestAnimationFrame.bind(window), noFrame: window.cancelAnimationFrame.bind(window),
    later: window.setTimeout.bind(window), every: window.setInterval.bind(window),
  }
  let since = null
  let lost = 0
  /** What wanted to happen meanwhile. */
  let waiting = []
  const sounds = new Set()
  let silenced = []

  __prometheus.game = () => {
    const clock = () => (since ?? real.now()) - lost
    performance.now = clock
    Clock.now = () => real.date() - lost - (since === null ? 0 : real.now() - since)
    // numbers of their own, because one that waited gets a new one from the browser
    const frames = new Map()
    let last = 0
    window.requestAnimationFrame = (run) => {
      const id = ++last
      const go = () => {
        if (since !== null) return void waiting.push(() => ask())
        if (frames.delete(id)) run(clock())
      }
      const ask = () => frames.has(id) && frames.set(id, real.frame(go))
      frames.set(id, 0)
      ask()
      return id
    }
    window.cancelAnimationFrame = (id) => {
      real.noFrame(frames.get(id))
      frames.delete(id)
    }
    const held = (what, more) => (typeof what === 'function' ? () => what(...more) : () => (0, eval)(String(what)))
    window.setTimeout = (what, ms, ...more) => {
      const run = held(what, more)
      return real.later(() => (since === null ? run() : waiting.push(run)), ms)
    }
    window.setInterval = (what, ms, ...more) => {
      const run = held(what, more)
      return real.every(() => since === null && run(), ms)
    }
    for (const name of ['AudioContext', 'webkitAudioContext']) {
      const Usual = window[name]
      if (Usual) window[name] = class extends Usual { constructor(...how) { super(...how); sounds.add(this) } }
    }
  }

  function hold(on) {
    if (on === (since !== null)) return
    if (on) {
      since = real.now()
      silenced = [...[...sounds].filter((c) => c.state === 'running').map((c) => (void c.suspend(), () => c.resume())), ...[...document.querySelectorAll('audio, video')].filter((m) => !m.paused).map((m) => (m.pause(), () => m.play()))]
      silenced.push(...document.getAnimations().filter((a) => a.playState === 'running').map((a) => (a.pause(), () => a.play())))
    } else {
      lost += real.now() - since
      since = null
      silenced.splice(0).forEach((go) => go())
      waiting.splice(0).forEach((go) => go())
    }
  }

  addEventListener('message', (e) => {
    const said = e.source === app && e.data?.prometheus
    if (typeof said?.hold !== 'boolean') return
    e.stopImmediatePropagation()
    hold(said.hold)
  }, true)
  // the big view fills the screen, and the page hears the keys then
  addEventListener('keydown', (e) => e.key === 'Escape' && app.postMessage({ creation: { escape: true } }, '*'), true)
})()
