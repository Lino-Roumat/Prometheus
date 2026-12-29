// How it looks when a model shows a file of the project or changes one, see core/src/files.

import { Diff } from '../agent/Diff'
import { field, value, type Kind } from '../steps/field'
import { text } from '../text'
import type { Message, Step } from '../types'

const t = text.files
const CHANGE = ['change_project_file', 'add_to_project_file']

const name = (s: Step) => field(s, 'name') ?? ''
export const fileIn = (s: Step) => field(s, 'file')
/** The same for something a model made in another chat: the version it showed, or that came of its change. */
export const versionIn = (s: Step) => field(s, 'version')
/** It puts a file in front of the person. One that a model only read is a line in the steps, and nothing more. */
export const opensFile = (s: Step) => ['show_project_file', ...CHANGE].includes(s.tool) && s.state === 'done' && !!(fileIn(s) ?? versionIn(s))
/** It changed one, whether that was taken back or not. */
export const changesFile = (s: Step) => CHANGE.includes(s.tool) && opensFile(s) && !value(s, 'same')
/** The files an answer changed. */
export const changedIn = (m: Message) => m.steps.filter(changesFile).map(fileIn)

const change: Kind = {
  mood: 'write',
  icon: 'pen',
  now: (s) => t.changing(name(s)),
  line: (s) => (s.state === 'failed' ? t.notChanged(name(s)) : value(s, 'same') ? t.same(name(s)) : t.changed(name(s))),
  more: (s) => field(s, 'diff') && <Diff text={field(s, 'diff')!} />,
}

export const fileKinds: Record<string, Kind> = {
  read_project_file: {
    mood: 'read',
    icon: 'file',
    now: (s) => t.reading(name(s)),
    reads: (s) => t.reading(name(s)),
    line: (s) => (s.state === 'failed' ? t.notShown : t.read(name(s))),
  },
  show_project_file: {
    mood: 'read',
    icon: 'file',
    now: (s) => t.opening(name(s)),
    reads: (s) => t.reading(name(s)),
    line: (s) => (s.state === 'failed' ? t.notShown : t.showed(name(s))),
  },
  ...Object.fromEntries(CHANGE.map((tool) => [tool, change])),
}
