// Excel saves dates as day counts and times as fractions of a day. Use an unambiguous
// calendar date and a 24-hour clock, independent of the PC's language and time zone.
const DAY = 86_400_000
const two = (n: number) => String(n).padStart(2, '0')

function builtIn(id: number) {
  if (id === 9 || id === 10) return id === 9 ? '0%' : '0.00%'
  if (id === 22) return 'm/d/yy h:mm'
  if (id === 46) return '[h]:mm:ss'
  if (id === 45 || id === 47) return 'mm:ss'
  if (id === 18 || id === 20) return 'h:mm'
  if ([19, 21, 32, 33, 55, 56].includes(id)) return 'h:mm:ss'
  if ((id >= 14 && id <= 17) || (id >= 27 && id <= 36) || (id >= 50 && id <= 58)) return 'yyyy-mm-dd'
  return ''
}

function format(code: string) {
  // Ignore quoted and escaped text, colour and locale declarations. [h] means elapsed hours.
  if (code.length > 512) return
  const pattern = code.toLowerCase().replace(/"[^"]*"|[\\_*].|\[(?![hms]+\])[^\]]*\]/g, '').split(';')[0]!
  if (pattern.includes('%')) {
    const decimals = /\.([0#]+)/.exec(pattern)?.[1] ?? ''
    const places = Math.min(15, decimals.length)
    const fixed = Math.min(places, decimals.lastIndexOf('0') + 1)
    return (n: number) => {
      const percent = (n * 100).toFixed(places)
      if (fixed === places) return percent + '%'
      const [whole, fraction = ''] = percent.split('.')
      const digits = fraction.slice(0, fixed) + fraction.slice(fixed).replace(/0+$/, '')
      return whole + (digits ? '.' + digits : '') + '%'
    }
  }
  const time = /[hs]/.test(pattern)
  const date = /[yd]/.test(pattern) || (!time && pattern.includes('m'))
  if (!date && !time) return
  const elapsed = /\[([hms])/.exec(pattern)?.[1]
  return (n: number, from1904: boolean) => {
    if (n < 0 || n >= 3_000_000) return String(n)
    const ms = Math.round(n * DAY)
    const days = Math.floor(ms / DAY)
    const result: string[] = []
    if (date) {
      // Excel's original calendar counts a fictitious leap day at serial 60.
      const epoch = from1904 ? Date.UTC(1904, 0, 1) : Date.UTC(1899, 11, days < 60 ? 31 : 30)
      result.push(!from1904 && days === 60 ? '1900-02-29' : new Date(epoch + days * DAY).toISOString().split('T')[0]!)
    }
    if (time) {
      const seconds = Math.floor(ms / 1000)
      const minutes = Math.floor(seconds / 60)
      const hours = Math.floor(minutes / 60)
      const h = elapsed === 'h' ? hours : hours % 24
      const m = elapsed === 'm' ? minutes : minutes % 60
      const s = elapsed === 's' ? seconds : seconds % 60
      const clock = elapsed === 's' ? two(s) : elapsed === 'm' ? two(m) : two(h) + ':' + two(m)
      const fraction = ms % 1000 ? '.' + String(ms % 1000).padStart(3, '0').replace(/0+$/, '') : ''
      result.push(clock + (elapsed !== 's' && (s || fraction || pattern.includes('s')) ? ':' + two(s) : '') + fraction)
    }
    return result.join(' ')
  }
}

/** A cell's s is an index into cellXfs, not the number format itself. */
export function numbers(styles: Element | undefined, from1904: boolean) {
  const custom = new Map<number, string>()
  const formats = new Map<number, ReturnType<typeof format>>()
  const cells: number[] = []
  for (const group of styles?.children ?? []) {
    if (group.localName === 'numFmts') {
      for (const f of group.children) custom.set(Number(f.getAttribute('numFmtId')), f.getAttribute('formatCode') ?? '')
    }
    if (group.localName === 'cellXfs') {
      for (const xf of group.children) if (xf.localName === 'xf') cells.push(Number(xf.getAttribute('numFmtId')))
    }
  }
  return (style: string | null, saved: string) => {
    const id = cells[Number(style)]
    if (id === undefined || !Number.isFinite(Number(saved))) return saved
    if (!formats.has(id)) formats.set(id, format(custom.get(id) ?? builtIn(id)))
    return formats.get(id)?.(Number(saved), from1904) ?? saved
  }
}
