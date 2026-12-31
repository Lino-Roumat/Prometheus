// Takes a picture of a game from inside its page. The seal lets nothing look at a page from the outside, and what is
// tried out is in no window that could be photographed. Only when the app asks for it, see src/panel/tryOut.ts.
(() => {
  /** Small enough to keep, large enough to see a figure of ten pixels. */
  const WIDE = 720
  const GOOD = 0.86
  /** Attributes that may stand in a picture. Models write others, and one of them would spoil all of it. */
  const NAME = /^[a-z_][\w.-]*$/i
  const all = (what, from = document) => [...from.querySelectorAll(what)]

  /** The games Phaser runs, for `measure.js`. */
  const games = []
  let keys = false
  /** Called right before the page itself. */
  __prometheus.camera = () => {
    // a drawing in 3D is gone as soon as it is shown, unless it is asked to stay
    const get = HTMLCanvasElement.prototype.getContext
    HTMLCanvasElement.prototype.getContext = function (kind, how) {
      return get.call(this, kind, /webgl/.test(kind) ? { ...how, preserveDrawingBuffer: true } : how)
    }
    // a file beside the page counts as a stranger's, and a drawing with a stranger's picture can't be read
    const src = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, 'src')
    Object.defineProperty(HTMLImageElement.prototype, 'src', { ...src, set(v) {
      this.crossOrigin ??= 'anonymous'
      src.set.call(this, v)
    } })
    const listen = EventTarget.prototype.addEventListener
    EventTarget.prototype.addEventListener = function (what, ...more) {
      if (/^key/.test(what) && (this === window || !(this instanceof Element) || this === document.body || this.matches('canvas'))) keys = true
      return listen.call(this, what, ...more)
    }
    if (window.Phaser?.Game) window.Phaser.Game = class extends window.Phaser.Game {
      constructor(...how) {
        super(...how)
        games.push(this)
      }
    }
  }
  __prometheus.games = games
  /** The page listens to the keyboard as a whole, and not only in a box for words. */
  __prometheus.keys = () => keys

  const asData = async (address) => {
    try {
      const file = await (await fetch(address)).blob()
      return await new Promise((go) => {
        const reader = new FileReader()
        reader.onload = () => go(reader.result)
        reader.onerror = () => go('')
        reader.readAsDataURL(file)
      })
    } catch {
      return ''
    }
  }
  const imageAsData = async (image) => {
    if (/^data:/.test(image.src)) return image.src
    try {
      const copy = Object.assign(document.createElement('canvas'), { width: image.naturalWidth, height: image.naturalHeight })
      copy.getContext('2d').drawImage(image, 0, 0)
      return copy.toDataURL()
    } catch {
      return asData(image.currentSrc || image.src)
    }
  }

  /** The style sheets as words. In the picture the page isn't the root any more. */
  async function styles() {
    const sheets = await Promise.all([...document.styleSheets, ...document.adoptedStyleSheets].map(async (s) => {
      try {
        return [...s.cssRules].map((r) => r.cssText).join('\n')
      } catch {
        return fetch(s.href).then((r) => r.text(), () => '')
      }
    }))
    let words = sheets.join('\n').replace(/:root\b/g, 'html')
    const wanted = new Set([...words.matchAll(/url\(\s*["']?((?!data:|#)[^"')]+)["']?\s*\)/g)].map((m) => m[1]))
    for (const address of [...wanted].slice(0, 20)) words = words.replaceAll(address, await asData(address))
    return words
  }

  /** A copy of the page that needs nothing from outside of it. */
  async function copy() {
    const page = document.documentElement.cloneNode(true)
    // in the picture every movement would begin again, so a message that came in a while ago would not be there yet
    const [here, there] = [all('*', document.documentElement), all('*', page)]
    for (const { effect } of document.getAnimations()) {
      const to = effect?.pseudoElement ? null : there[here.indexOf(effect?.target)]
      if (!to?.style) continue
      const how = getComputedStyle(effect.target)
      for (const key of new Set(effect.getKeyframes().flatMap(Object.keys))) {
        const name = key.startsWith('--') ? key : key.replace(/[A-Z]/g, (l) => `-${l.toLowerCase()}`)
        if (how.getPropertyValue(name)) to.style.setProperty(name, how.getPropertyValue(name), 'important')
      }
    }
    const parts = 'canvas, img, video, input, textarea, select'
    const [were, are] = [all(parts), all(parts, page)]
    await Promise.all(were.map(async (from, n) => {
      const to = are[n]
      if (from.matches('input')) {
        to.setAttribute('value', from.value)
        to.toggleAttribute('checked', from.checked)
      } else if (from.matches('textarea')) to.textContent = from.value
      else if (from.matches('select')) [...to.options].forEach((o, i) => o.toggleAttribute('selected', i === from.selectedIndex))
      else {
        // rules for a canvas don't fit a picture, so it brings what they came to
        const [picture, how] = [document.createElement('img'), getComputedStyle(from)]
        for (const name of how) picture.style.setProperty(name, how.getPropertyValue(name))
        // without the game a picture would only mislead, so then there is none
        const what = from.matches('canvas') ? from.toDataURL() : from.matches('img') ? await imageAsData(from) : ''
        if (what) picture.src = what
        to.replaceWith(picture)
      }
    }))
    all('script, style, link, meta, noscript, iframe, title, template', page).forEach((e) => e.remove())
    for (const e of [page, ...all('*', page)]) {
      for (const { name } of [...e.attributes]) if (/^on/i.test(name) || !(NAME.test(name) || /^(?:xmlns|xlink):?\w*$/.test(name))) e.removeAttribute(name)
    }
    const style = document.createElement('style')
    // while the picture opens it has no size yet, and a width that changes slowly would still be on its way from nothing
    style.textContent = `${await styles()}\n*, ::before, ::after { transition: none !important; animation: none !important }`
    page.prepend(style)
    return page
  }

  /** Draws the page as it is now. */
  __prometheus.draw = async () => {
    const [wide, high] = [innerWidth, innerHeight]
    // eslint-disable-next-line no-control-regex
    const words = new XMLSerializer().serializeToString(await copy()).replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f\ufffe\uffff]/g, '')
    const size = getComputedStyle(document.documentElement).fontSize
    const drawing = `<svg xmlns="http://www.w3.org/2000/svg" width="${wide}" height="${high}" style="font-size:${size}"><foreignObject x="0" y="0" width="${wide}" height="${high}"><div xmlns="http://www.w3.org/1999/xhtml" style="display:flow-root;height:${high}px;transform:translate(${-scrollX}px,${-scrollY}px)">${words}</div></foreignObject></svg>`
    const image = new Image()
    image.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(drawing)}`
    await image.decode()
    const by = Math.min(1, WIDE / wide)
    const out = Object.assign(document.createElement('canvas'), { width: Math.round(wide * by), height: Math.round(high * by) })
    const pen = out.getContext('2d', { willReadFrequently: true })
    const colours = [document.documentElement, document.body].filter(Boolean).map((e) => getComputedStyle(e).backgroundColor)
    for (const colour of ['#fff', ...colours.reverse()]) {
      pen.fillStyle = colour
      pen.fillRect(0, 0, out.width, out.height)
    }
    pen.drawImage(image, 0, 0, out.width, out.height)
    return { out, pen, by }
  }

  /** The page as it looks now, and what is wrong with that. Null when it can't be drawn. */
  __prometheus.shoot = async () => {
    try {
      const now = await __prometheus.draw()
      let wrong = __prometheus.measure(now)
      if (wrong.length) {
        // something that blinks or comes in slowly is only wrong for a moment
        await new Promise((go) => window.setTimeout(go, 500))
        const again = __prometheus.measure(await __prometheus.draw())
        wrong = wrong.filter((w) => again.includes(w))
      }
      return { picture: now.out.toDataURL('image/jpeg', GOOD), wrong }
    } catch {
      return null
    }
  }
})()
