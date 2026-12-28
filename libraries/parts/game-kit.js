// The game engine Kaplay with the kit of Prometheus around it, for pages that say <script src="game-kit.js"></script>.
// It needs nothing of the app, because the same file also goes along with a game that is shared.

import kaplay from 'kaplay'
import { startGame } from '../game/start.js'

Object.assign(window, { kaplay, kaboom: kaplay, startGame })
if (window.__prometheus) __prometheus.libraries.kaplay = { default: kaplay }
