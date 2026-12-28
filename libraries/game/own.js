// Pictures that are not in the kit: any emoji, and files of the person. A small model can't draw a fox, but it knows 🦊.

const EMOJI = /^\p{Extended_Pictographic}[\p{Emoji_Modifier}\u200d\ufe0f\p{Extended_Pictographic}]*$/u
const FILE = /\.(?:png|jpe?g|gif|webp|svg)$/i
/** Animals, vehicles and people look to the left in every font, and heroes of the kit to the right. */
const LEFT = /^[\u{1F400}-\u{1F42C}\u{1F433}\u{1F43F}\u{1F980}-\u{1F9AE}\u{1F681}-\u{1F6B2}\u{1F6B4}-\u{1F6B6}\u{1F6E5}-\u{1F6FC}\u{1F3C2}-\u{1F3C7}\u{1F54A}\u{2708}]/u
const drawn = new Map()

export const isEmoji = (name) => EMOJI.test(name)
export const isFile = (name) => name.startsWith('data:') || FILE.test(name)

/** Its name for people and for models. The files of a chat come as an address that holds all of them, with the name behind. */
export const shortName = (name) => (name.startsWith('data:') ? decodeURIComponent(name.split('#')[1] ?? 'own picture') : name)

/** An emoji as a picture, in the look of the game. */
export function drawEmoji(name, look) {
  const key = look + name
  if (drawn.has(key)) return drawn.get(key)
  const big = 192
  const canvas = Object.assign(document.createElement('canvas'), { width: big, height: big })
  const on = canvas.getContext('2d', { willReadFrequently: true })
  on.font = `${big * 0.76}px "Segoe UI Emoji", "Apple Color Emoji", "Noto Color Emoji", sans-serif`
  on.textAlign = 'center'
  on.textBaseline = 'middle'
  if (LEFT.test(name)) on.setTransform(-1, 0, 0, 1, big, 0)
  on.fillText(name, big / 2, big / 2)
  const around = edges(on.getImageData(0, 0, big, big).data, big)
  const made = around ? cut(canvas, around, look === 'pixel') : { src: canvas.toDataURL(), size: [1, 1] }
  const picture = { ...made, at: [0, 0], frames: 1, moves: {}, from: look }
  drawn.set(key, picture)
  return picture
}

/** What of it is drawn at all: left, top, right and bottom. */
function edges(data, big) {
  let [l, t, r, b] = [big, big, -1, -1]
  for (let y = 0; y < big; y++) for (let x = 0; x < big; x++) if (data[(y * big + x) * 4 + 3] > 40) { l = Math.min(l, x); r = Math.max(r, x); t = Math.min(t, y); b = Math.max(b, y) }
  return r < 0 ? null : [l, t, r + 1, b + 1]
}

/** Without the empty room around it, so that it stands on the ground. A pixel look has as few dots as the others. */
function cut(from, [l, t, r, b], pixel) {
  const [w, h] = [r - l, b - t]
  const longest = Math.max(w, h)
  const [dots, by] = pixel ? [18, 6] : [longest, 1]
  const [dw, dh] = [Math.max(1, Math.round((w / longest) * dots)), Math.max(1, Math.round((h / longest) * dots))]
  const small = Object.assign(document.createElement('canvas'), { width: dw, height: dh })
  const on = small.getContext('2d')
  on.imageSmoothingQuality = 'high'
  on.drawImage(from, l, t, w, h, 0, 0, dw, dh)
  if (pixel) {
    const dotsNow = on.getImageData(0, 0, dw, dh)
    for (let n = 3; n < dotsNow.data.length; n += 4) dotsNow.data[n] = dotsNow.data[n] > 110 ? 255 : 0
    on.putImageData(dotsNow, 0, 0)
  }
  const out = Object.assign(document.createElement('canvas'), { width: dw * by, height: dh * by })
  const to = out.getContext('2d')
  to.imageSmoothingEnabled = false
  to.drawImage(small, 0, 0, dw * by, dh * by)
  return { src: out.toDataURL(), size: [(w / longest) * 1.02, (h / longest) * 1.02] }
}
