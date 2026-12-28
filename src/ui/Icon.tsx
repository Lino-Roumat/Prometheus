const PATHS = {
  plus: <path d="M12 5v14M5 12h14" />,
  projects: <><rect x="4" y="4" width="6.5" height="6.5" rx="1.5" /><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.5" /><rect x="4" y="13.5" width="6.5" height="6.5" rx="1.5" /><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.5" /></>,
  search: <><circle cx="11" cy="11" r="6.5" /><path d="M16 16l4.5 4.5" /></>,
  gear: <><path d="M4 7h9M19 7h1M4 17h1M11 17h9" /><circle cx="16" cy="7" r="2.5" /><circle cx="8" cy="17" r="2.5" /></>,
  down: <path d="M7 10l5 5 5-5" />,
  left: <path d="M14 7l-5 5 5 5" />,
  right: <path d="M10 7l5 5-5 5" />,
  back: <path d="M19 12H5M11 6l-6 6 6 6" />,
  up: <path d="M12 19V5M6 11l6-6 6 6" />,
  check: <path d="M5 12.5l4.5 4.5L19 7.5" />,
  copy: <><rect x="8.5" y="8.5" width="11" height="11" rx="2" /><path d="M15.5 5.5v-1h-11v11h1" /></>,
  branch: <><circle cx="7" cy="6" r="2" /><circle cx="7" cy="18" r="2" /><circle cx="17" cy="8" r="2" /><path d="M7 8v8M17 10c0 4-10 2-10 6" /></>,
  redo: <path d="M5 12a7 7 0 1 0 2.1-5L5 9M5 4.5V9h4.5" />,
  pen: <path d="M4.5 19.5l1-4L16 5l3 3L8.5 18.5z" />,
  bin: <path d="M4.5 7h15M9.500 7V4.500h5V7M6.500 7l1 12.500h9l1-12.500" />,
  file: <path d="M6 3.5h8l4.5 4.5v12.5h-12.5zM14 3.5v4.5h4.5" />,
  panel: <><rect x="3.5" y="4.5" width="17" height="15" rx="2" /><path d="M14 4.5v15" /><path d="M14 4.5h4.500a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H14z" fill="currentColor" stroke="none" opacity=".3" /></>,
  beside: <><rect x="3.5" y="4.5" width="17" height="15" rx="2" /><path d="M12 4.5v15" /></>,
  web: <><rect x="3.5" y="4.5" width="17" height="15" rx="2" /><path d="M3.5 9h17" /></>,
  image: <><rect x="3.5" y="4.5" width="17" height="15" rx="2" /><path d="M4 16.500l4.500-4.500 3.500 3.500 3-3 5 5" /></>,
  globe: <><circle cx="12" cy="12" r="8.5" /><path d="M3.5 12h17M12 3.5c5 5 5 12 0 17M12 3.5c-5 5-5 12 0 17" /></>,
  code: <path d="M9 7l-5 5 5 5M15 7l5 5-5 5" />,
  save: <path d="M12 4v11M7.5 10.5L12 15l4.5-4.5M4.5 19.5h15" />,
  minimize: <path d="M6 12h12" />,
  maximize: <rect x="6.5" y="6.5" width="11" height="11" />,
  close: <path d="M6.5 6.5l11 11M17.5 6.5l-11 11" />,
  more: <path d="M6 12h.01M12 12h.01M18 12h.01" strokeWidth="2.2" />,
  star: <path d="M12 4l2.5 5.200 5.700.8-4.100 4 1 5.700-5.100-2.700-5.100 2.700 1-5.700-4.100-4 5.700-.8z" />,
  play: <path d="M8 5.500v13l11-6.500z" />,
  stop: <rect x="7" y="7" width="10" height="10" rx="1.5" fill="currentColor" stroke="none" />,
  pull: <><circle cx="7" cy="6" r="2.3" /><circle cx="7" cy="18" r="2.3" /><circle cx="17" cy="18" r="2.3" /><path d="M7 8.3v7.4M17 15.7V9.5a3 3 0 0 0-3-3h-3M13.3 4l-2.5 2.5L13.3 9" /></>,
  speech: <path d="M5 5h14a1 1 0 0 1 1 1v9.5a1 1 0 0 1-1 1h-7l-4 3.5v-3.5H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z" />,
  menu: <path d="M4 7h16M4 12h16M4 17h16" />,
  camera: <><path d="M14.500 5h-5L7.500 7.500h-3a1.500 1.500 0 0 0-1.500 1.500v9a1.500 1.500 0 0 0 1.500 1.500h15a1.500 1.500 0 0 0 1.500-1.500v-9a1.500 1.500 0 0 0-1.500-1.500h-3z" /><circle cx="12" cy="13" r="3.200" /></>,
  pc: <><rect x="3.500" y="4.500" width="17" height="11.500" rx="2" /><path d="M8.500 20h7M12 16v4" /></>,
  phone: <><rect x="7" y="3.500" width="10" height="17" rx="2" /><path d="M11 17.500h2" /></>,
  diagram: <><rect x="8.500" y="3.500" width="7" height="5" rx="1.2" /><rect x="3.500" y="15.500" width="7" height="5" rx="1.2" /><rect x="13.500" y="15.500" width="7" height="5" rx="1.2" /><path d="M12 8.500v3.500M7 15.500V12h10v3.500" /></>,
  larger: <path d="M14 5h5v5M19 5l-6 6M10 19H5v-5M5 19l6-6" />,
  smaller: <path d="M19 10h-5V5M14 10l6-6M5 14h5v5M10 14l-6 6" />,
  creations: <><path d="M12 3.500l2.200 5.300 5.300 2.200-5.300 2.200L12 18.500l-2.200-5.300L4.500 11l5.300-2.200z" /><path d="M18.500 16v4.500M16.250 18.250h4.500" /></>,
  box: <path d="M4 5h16v4H4zM5.5 9v10h13V9M10 13h4" />,
  lock: <><rect x="5.5" y="10.500" width="13" height="9" rx="1.500" /><path d="M8.500 10.500V8a3.500 3.500 0 0 1 7 0v2.500" /></>,
  point: <><path d="M10.5 10.500l9.500 3.600-4.300 1.600-1.600 4.300z" /><path d="M4.500 8.500V7A2.500 2.500 0 0 1 7 4.500h1.500M12.500 4.500h1.500A2.500 2.500 0 0 1 16.500 7v1M4.500 12.500V14A2.500 2.500 0 0 0 7 16.500h1" /></>,
  // what a model does, see src/steps
  read: <path d="M12 6.5C10 5 7 4.500 3.500 5v13c3.500-.5 6.500 0 8.500 1.500 2-1.500 5-2 8.500-1.500V5C17 4.500 14 5 12 6.500zM12 6.500v13" />,
  fresh: <><path d="M12.500 20.500H6v-17h8l4.500 4.500v4M14 3.500V8h4.500" /><path d="M18 15.500v5M15.500 18h5" /></>,
  folder: <path d="M3.500 18.500v-13h6l2 2.500h9v10.500z" />,
  terminal: <><rect x="3.5" y="4.5" width="17" height="15" rx="2" /><path d="M7.500 9l3 3-3 3M12.500 15h4" /></>,
  flask: <path d="M9 3.500h6M10 3.500v6L4.800 18a1.700 1.700 0 0 0 1.500 2.500h11.400a1.700 1.700 0 0 0 1.500-2.500L14 9.500v-6M7.500 14.500h9" />,
  list: <path d="M4 6.500l1.500 1.500L8 5M4 12.500L5.500 14 8 11M4 18.500L5.500 20 8 17M11.500 6.500H20M11.500 12.500H20M11.500 18.500H20" />,
  tools: <path d="M20 7.500a4.800 4.800 0 0 1-6.500 5.500L7 19.500a1.800 1.800 0 0 1-2.500-2.500L11 10.500A4.800 4.800 0 0 1 16.500 4l-2.700 2.700.4 3.100 3.100.4z" />,
  eye: <><path d="M3 12c4.500-7.500 13.500-7.500 18 0-4.500 7.500-13.500 7.500-18 0z" /><circle cx="12" cy="12" r="2.700" /></>,
  history: <><path d="M4.500 12a7.500 7.500 0 1 0 2.300-5.400L4.500 9M4.500 4.500V9H9" /><path d="M12 8v4.500l3 1.500" /></>,
  issue: <><circle cx="12" cy="12" r="8.500" /><circle cx="12" cy="12" r="1.500" fill="currentColor" /></>,
  merge: <><circle cx="7" cy="6" r="2.300" /><circle cx="7" cy="18" r="2.300" /><circle cx="17" cy="14" r="2.300" /><path d="M7 8.300v7.400M7 8.300c0 4 3.500 5.700 7.700 5.700" /></>,
  repo: <path d="M18.500 16.500H7.500a2 2 0 0 0-2 2V5.500a2 2 0 0 1 2-2h11v17h-11a2 2 0 0 1-2-2M9.500 7.500h5" />,
  question: <><circle cx="12" cy="12" r="8.500" /><path d="M9.500 9.700a2.500 2.500 0 1 1 3.600 2.300c-.8.400-1.100.9-1.100 1.700M12 16.500h.01" /></>,
  threads: <><circle cx="6" cy="12" r="2.300" /><circle cx="18" cy="6" r="2.300" /><circle cx="18" cy="18" r="2.300" /><path d="M8.300 12h7M8 10.800l7.900-3.700M8 13.200l7.900 3.700" /></>,
  memory: <path d="M12 6.200A2.700 2.700 0 0 0 6.900 7.300a3 3 0 0 0-2.100 4.500 3 3 0 0 0 1.400 4.800A2.800 2.800 0 0 0 12 17.800zM12 6.200a2.700 2.700 0 0 1 5.100 1.100 3 3 0 0 1 2.100 4.500 3 3 0 0 1-1.400 4.800A2.800 2.800 0 0 1 12 17.800M9.200 11.200c1.200 0 1.800.6 1.800 1.800M14.800 11.200c-1.200 0-1.800.6-1.800 1.800" />,
  bulb: <path d="M9.500 17.500h5M10.500 20.500h3M9.500 17.500c0-2-3-3.200-3-7a5.500 5.500 0 0 1 11 0c0 3.800-3 5-3 7" />,
  scales: <path d="M12 4v16M8.500 20h7M5 7h14M5 7l-2.500 6.500h5zM19 7l-2.500 6.500h5zM2.500 13.500a2.500 2.500 0 0 0 5 0M16.500 13.500a2.500 2.500 0 0 0 5 0" />,
  calculator: <><rect x="5.5" y="3.500" width="13" height="17" rx="2" /><path d="M8.500 7.500h7M9 12h.01M12 12h.01M15 12h.01M9 16h.01M12 16h.01M15 16h.01" /></>,
  pin: <path d="M9 4h6M10 4v6l-3 4h10l-3-4V4M12 14v6" />,
  // skills
  cap: <path d="M12 5.500L2.500 10l9.500 4.500L21.500 10zM6.500 12v4.500c3 2.300 8 2.300 11 0V12M21.500 10v5" />,
  flame: <path d="M12.500 3.500c.5 3.500 5 5.500 5 10.500a5.500 5.500 0 0 1-11 0c0-2 1-3.500 2-4.500.3 1.500 1 2.300 2 2.500-.6-3 .3-6.500 2-8.500z" />,
  megaphone: <path d="M4 10v4h3.500l8 4.500v-13l-8 4.500zM7.500 14L9 19.500h2.500l-1.200-3.900M18.500 9.500a3.500 3.500 0 0 1 0 5" />,
  short: <path d="M5 7.500h14M5 12h8M5 16.500h4" />,
  palette: <><path d="M12 3.500a8.500 8.500 0 1 0 0 17c1.500 0 2.100-1 1.600-2.200-.6-1.500.2-2.600 1.700-2.600h1.900a3.300 3.300 0 0 0 3.300-3.300c0-5-3.900-8.900-8.500-8.900z" /><path d="M7.500 12.500h.01M9 8.500h.01M13.500 7.500h.01M17 10.500h.01" strokeWidth="2.200" /></>,
  game: <><path d="M7.500 7.500h9a4.500 4.500 0 0 1 4.400 5.400l-.6 2.900a2.300 2.300 0 0 1-4.100.9L15 15H9l-1.200 1.700a2.300 2.300 0 0 1-4.100-.9l-.6-2.900A4.500 4.500 0 0 1 7.500 7.500z" /><path d="M8.500 9.800v3M7 11.300h3M15.500 10.200h.01M17.300 12.200h.01" /></>,
  /** A small ghost made of pixels. */
  sound: <><path d="M4.500 9.500v5h3.500l4.500 4v-13l-4.500 4z" /><path d="M15.500 9.500a3.500 3.500 0 0 1 0 5M18 7a7 7 0 0 1 0 10" /></>,
  share: <><circle cx="17.5" cy="6" r="2.500" /><circle cx="6.500" cy="12" r="2.500" /><circle cx="17.500" cy="18" r="2.500" /><path d="M8.700 10.800l6.600-3.600M8.700 13.200l6.600 3.600" /></>,
  sprite: <><path d="M8 4.500h8v2h2.500v13h-2.500v-2h-2.500v2h-3v-2H8v2H5.500v-13H8z" /><path d="M9.500 10h.01M14.500 10h.01" strokeWidth="2.4" /></>,
  wand: <path d="M4.500 19.500L15 9M13 7l4 4M17.500 3.500v3M16 5h3M20 12v2.500M18.800 13.200h2.500M10 3.500V6M8.800 4.800h2.500" />,
  bug: <><rect x="8" y="8" width="8" height="11.500" rx="4" /><path d="M9.500 8.300a2.500 2.500 0 0 1 5 0M12 12v7.500M8 11.500H4.500M8 15H4M8.700 17.800L6 20.500M16 11.500h3.500M16 15h4M15.300 17.800L18 20.500" /></>,
  table: <><rect x="4" y="5" width="16" height="14" rx="1.500" /><path d="M4 9.700h16M4 14.300h16M10 5v14" /></>,
  slides: <path d="M3.500 5h17M5 5v10.500h14V5M12 15.500v3M8.500 20.500l3.500-2 3.500 2" />,
}

export type IconName = keyof typeof PATHS

export function Icon({ name, size = 18, filled }: { name: IconName; size?: number; filled?: boolean }) {
  return (
    <svg aria-hidden width={size} height={size} viewBox="0 0 24 24" fill={filled ? 'currentColor' : 'none'} stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round">
      {PATHS[name]}
    </svg>
  )
}

/** Three bars that fill up with the reasoning effort. Max is above them: the fire that Prometheus brought. */
export function Bars({ level }: { level: 0 | 1 | 2 | 3 | 4 }) {
  if (level > 3) {
    return (
      <svg aria-hidden width="18" height="18" viewBox="0 0 9 9" shapeRendering="crispEdges">
        <path fill="var(--local)" d="M4 0h1v1h1v1h1v1h1v4h-1v1h-1v1H3V8H2V7H1V4h1V3h1v1h1z" />
        <path fill="#ffd25e" d="M4 4h1v1h1v2h-1v1h-1v-1h-1v-1h1z" />
      </svg>
    )
  }
  const bars = ['M0 6h2v3h-2z', 'M3 3h2v6h-2z', 'M6 0h2v9h-2z']
  return (
    <svg aria-hidden width="18" height="18" viewBox="0 0 9 9" shapeRendering="crispEdges" fill="currentColor">
      {bars.map((d, n) => <path key={d} d={d} opacity={n < level ? 1 : 0.25} />)}
    </svg>
  )
}
