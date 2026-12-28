import { music, sound } from '../sounds/index.ts'

// many games have something of their own called "sound" or "music", so the same is there under another name too
Object.assign(window, { sound, music, readySound: sound, readyMusic: music })
