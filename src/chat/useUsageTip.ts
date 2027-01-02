import { useLayoutEffect, useRef } from 'react'

/** Float above the composer without covering it or enlarging it, even in a short window. */
export function useUsageTip(shown: boolean, show: (open: boolean) => void) {
  const card = useRef<HTMLDivElement>(null)
  useLayoutEffect(() => {
    const box = card.current
    if (!box) return
    const ring = box.parentElement!
    const composer = ring.closest('.composer')!
    const viewport = window.visualViewport
    const place = () => {
      const r = ring.getBoundingClientRect(), c = composer.getBoundingClientRect()
      const left = (viewport?.offsetLeft ?? 0) + 8, top = (viewport?.offsetTop ?? 0) + 8
      const right = left + (viewport?.width ?? innerWidth) - 16, bottom = top + (viewport?.height ?? innerHeight) - 16
      const above = Math.max(0, Math.min(c.top, bottom) - top), below = Math.max(0, bottom - Math.max(c.bottom, top))
      // If the keyboard leaves less than a line above, use the other side only if it has more room.
      const under = above < 32 && below > above
      const room = under ? below : above
      box.style.setProperty('--reading-room', room + 'px')
      box.style.maxWidth = Math.max(0, right - left) + 'px'
      box.style.visibility = room < 2 ? 'hidden' : ''
      box.style.left = Math.max(left, Math.min(right - box.offsetWidth, r.left)) + 'px'
      box.style.top = (under ? Math.max(top, c.bottom) : Math.max(top, Math.min(c.top, bottom) - box.offsetHeight)) + 'px'
    }
    // Leave the gap over the message box clickable, but allow a slow pointer to cross it to read or scroll the card.
    const move = (e: PointerEvent) => {
      if (e.pointerType === 'touch' || ring.contains(document.activeElement) || ring.contains(e.target as Node)) return
      const r = ring.getBoundingClientRect(), c = box.getBoundingClientRect()
      // Rounded corners may hit the composer even when the pointer is inside the card bounds.
      if (e.clientX >= c.left && e.clientX <= c.right && e.clientY >= c.top && e.clientY <= c.bottom) return
      // A diagonal path to a wide card can leave the ring at its side before crossing the gap.
      const between = (e.clientY >= c.bottom && e.clientY <= r.bottom) || (e.clientY >= r.top && e.clientY <= c.top)
      if (between &&
        e.clientX >= Math.min(c.left, r.left) && e.clientX <= Math.max(c.right, r.right)) return
      show(false)
    }
    const leave = () => { if (!ring.contains(document.activeElement)) show(false) }
    place()
    const size = new ResizeObserver(place)
    size.observe(box)
    size.observe(composer)
    viewport?.addEventListener('resize', place)
    viewport?.addEventListener('scroll', place)
    window.addEventListener('resize', place)
    window.addEventListener('scroll', place, true)
    document.addEventListener('pointermove', move)
    document.documentElement.addEventListener('pointerleave', leave)
    return () => {
      size.disconnect()
      viewport?.removeEventListener('resize', place)
      viewport?.removeEventListener('scroll', place)
      window.removeEventListener('resize', place)
      window.removeEventListener('scroll', place, true)
      document.removeEventListener('pointermove', move)
      document.documentElement.removeEventListener('pointerleave', leave)
    }
  }, [shown, show])
  return card
}
