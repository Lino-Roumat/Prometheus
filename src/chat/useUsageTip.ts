import { useLayoutEffect, useRef } from 'react'

/** Position a usage tooltip against its trigger without making the message row grow. */
export function useUsageTip(shown: boolean, aboveComposer = false) {
  const card = useRef<HTMLDivElement>(null)
  useLayoutEffect(() => {
    const box = card.current
    if (!box) return
    const place = () => {
      const r = box.parentElement!.getBoundingClientRect()
      box.style.left = Math.max(8, Math.min(innerWidth - box.offsetWidth - 8, r.left)) + 'px'
      const edge = (aboveComposer && box.closest('.composer')?.getBoundingClientRect()) || r
      const top = edge.top > box.offsetHeight + 8 ? edge.top - box.offsetHeight : edge.bottom
      box.style.top = Math.max(8, Math.min(innerHeight - box.offsetHeight - 8, top)) + 'px'
    }
    place()
    // A warning can appear while the pointer is still on the ring. Keep it above its trigger.
    const size = new ResizeObserver(place)
    size.observe(box)
    window.addEventListener('resize', place)
    window.addEventListener('scroll', place, true)
    return () => {
      size.disconnect()
      window.removeEventListener('resize', place)
      window.removeEventListener('scroll', place, true)
    }
  }, [shown, aboveComposer])
  return card
}
