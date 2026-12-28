// Sprites on a plain canvas, for games that draw everything by themselves.

const TRANSPARENT = /\ufe0f/g
const bare = (words: string) => words.trim().replace(TRANSPARENT, '')

/** Every canvas draws sprites with sharp pixels from now on, whether the page thinks of it or not. Returns a way to say
 *  which signs are drawn as sprites: many games show 👺 for a goblin, and nothing else in them has to change. */
export function onCanvas(isOurs: (picture: unknown) => boolean, pictureOf: (look: string) => HTMLCanvasElement) {
  const signs = new Map<string, HTMLCanvasElement>()
  const pen = CanvasRenderingContext2D.prototype
  const { drawImage, fillText } = pen

  pen.drawImage = function (this: CanvasRenderingContext2D, ...all: unknown[]) {
    const was = this.imageSmoothingEnabled
    if (isOurs(all[0])) this.imageSmoothingEnabled = false
    ;(drawImage as (...all: unknown[]) => void).apply(this, all)
    this.imageSmoothingEnabled = was
  }
  pen.fillText = function (words: string, x: number, y: number, ...most: number[]) {
    const picture = signs.size ? signs.get(bare(String(words))) : undefined
    if (!picture) return (fillText as (...all: unknown[]) => void).call(this, words, x, y, ...most)
    const high = Number(/([\d.]+)px/.exec(this.font)?.[1] ?? 16)
    // a sign is a little wider than its letters are high
    const size = high * 1.2
    const across = { left: 0, start: 0, center: 0.5, right: 1, end: 1 }[this.textAlign]
    const down = { top: 0, hanging: 0.05, middle: 0.5, alphabetic: 0.82, ideographic: 0.95, bottom: 1 }[this.textBaseline]
    this.drawImage(picture, x - size * across, y - size * down, size, size)
  }
  return (all: Record<string, string>) => {
    for (const [sign, look] of Object.entries(all)) signs.set(bare(sign), pictureOf(look))
  }
}
