// Holds a game still, so that the person can rest, or point at something in it. Everything that makes a page move
// stands still: its drawings, its timers, its clock, its sounds and its animations. Only a page that plays gets this,
// see src/panel/game.ts. Runs before the page, and the app says when.
(() => {
  const app = parent
  const real = { now: performance.now.bind(performance), date: Date.now, frame: requestAnimationFrame.bind(window), noFrame: cancelAnimationFrame.bind(window), later: setTimeout.bind(window), every: setInterval.bind(window) }
  /** Since when it stands still, and how long it did all in all. */
  let since = null
  let lost = 0
  /** What came due meanwhile. */
  let due = []
  const sounds = new Set()
  /** What was playing, to go on with it. */
  let silenced = []
  const clock = () => (since ?? real.now()) - lost

  __prometheus.game = () => {
    performance.now = clock
    Date.now = () => Math.round(real.date() - real.now() + clock())
    // numbers of its own, because a picture that waited gets a new one from the browser
    const frames = new Map()
    let last = 0
    window.requestAnimationFrame = (run) => {
      const id = ++last
      const ask = () => frames.has(id) && frames.set(id, real.frame(() => {
        if (since !== null) return void due.push(ask)
        frames.delete(id)
        run(clock())
      }))
      frames.set(id, 0)
      ask()
      return id
    }
    window.cancelAnimationFrame = (id) => {
      real.noFrame(frames.get(id))
      frames.delete(id)
    }
    const call = (what, more) => (typeof what === 'function' ? () => what(...more) : () => (0, eval)(String(what)))
    window.setTimeout = (what, ms, ...more) => {
      const run = call(what, more)
      return real.later(() => (since === null ? run() : void due.push(run)), ms)
    }
    window.setInterval = (what, ms, ...more) => {
      const run = call(what, more)
      return real.every(() => since === null && run(), ms)
    }
    const Sound = window.AudioContext
    window.AudioContext = window.webkitAudioContext = class extends Sound {
      constructor(...how) {
        super(...how)
        sounds.add(this)
      }
    }
    // it hears no new keys while it stands still, but one that was held is let go
    for (const name of ['keydown', 'pointerdown', 'mousedown', 'touchstart', 'click', 'wheel'])
      addEventListener(name, (e) => since !== null && e.key !== 'Escape' && e.stopImmediatePropagation(), true)
    // the page has the keyboard, also when it fills the whole screen
    addEventListener('keydown', (e) => e.key === 'Escape' && app.postMessage({ creation: { escape: true } }, '*'), true)
  }

  function hold(on) {
    if (on === (since !== null)) return
    if (on) {
      since = real.now()
      for (const s of sounds) if (s.state === 'running') silenced.push([s.suspend(), () => s.resume()])
      for (const m of document.querySelectorAll('audio, video')) if (!m.paused) silenced.push([m.pause(), () => m.play()])
      for (const a of document.getAnimations()) if (a.playState === 'running') silenced.push([a.pause(), () => a.play()])
      return
    }
    lost += real.now() - since
    since = null
    for (const [, goOn] of silenced.splice(0)) goOn()
    for (const run of due.splice(0)) run()
  }

  addEventListener('message', (e) => {
    const said = e.source === app && e.data?.prometheus
    if (typeof said?.hold !== 'boolean') return
    e.stopImmediatePropagation()
    hold(said.hold)
  }, true)
})()
