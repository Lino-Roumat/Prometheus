import { BuildPlan } from '../agent/ToDo'
import { Circle } from '../chat/ContextRing'
import { contextUsed } from '../chat/contextUsage'
import { UsageCard } from '../chat/UsageCard'
import { RepositoryWork } from '../github/Work'
import { Plan } from '../plan/Plan'
import { pointsOf } from '../plan/points'
import { text } from '../text'
import type { Message, Step, Usage } from '../types'
import { Icon } from '../ui/Icon'
import { Nano } from '../ui/Nano'
import { Row } from '../steps/Steps'
import '../steps/steps.css'

const plan: Step = { id: 'tour-plan', tool: 'plan', round: 1, state: 'done', bodyAt: 0, thinkingAt: 0, totalMs: null,
  shown: { points: text.tour.activityPoints.map(point => ({ text: point })) } }

export const PlanningPicture = () => <div className="steps">
  <BuildPlan live parts={text.tour.buildSteps.map((name, i) => ({ name, done: i === 0 }))} />
  <Plan points={pointsOf(plan)} live={false} latest={false} />
</div>

export const ChecklistPicture = () => <div className="steps"><Plan points={pointsOf(plan)} live latest /></div>

/** The real expanded checklist, in the activity after one click on the status. */
export const ActivityPicture = () => (
  <div className="tour-activity">
    <div className="status">
      <Nano mood="read" size={40} place="local" />
      <span className="step-line">{text.chat.reads.result(1)}<Icon name="down" size={16} /></span>
    </div>
    <div className="steps">
      <Plan points={pointsOf(plan)} live latest />
      <div className="step"><Icon name="file" /><span>{text.files.read('game.js')}</span><Icon name="right" size={16} /></div>
    </div>
  </div>
)

const usage: Usage = { input: 11_600, output: 800, context: 12_400, limit: 32_768, speed: 40, inputGuessed: false, outputGuessed: false }
const sample: Message = {
  id: 'tour-usage', chatId: 'tour-usage', parentId: null, role: 'assistant', body: '', thinking: '', state: 'done', problem: null,
  model: null, modelName: text.tour.usageModel, place: 'local', thinkingMs: 8_000, totalMs: 28_000, usage,
  leftOut: 0, filesLeft: null, factsLeft: 0, memory: null, steps: [], changes: null, createdAt: 0, files: [],
  earlier: null, copied: false, writtenBy: null, givenBy: null, brings: [], skill: null, without: [], told: [],
}

// Sample repository evidence, independent of the current project.
const repository: Message = { ...sample, id: 'tour-repository', steps: [
  { ...plan, id: 'tour-latest', tool: 'get_latest', shown: {} },
  { ...plan, id: 'tour-read', tool: 'read_file', shown: { path: 'game.js', from: 1, to: 8, of: 8, bytes: 160 } },
  { ...plan, id: 'tour-checks', tool: 'read_github', shown: { part: 'checks', count: 2, failed: 0 } },
] }
const records = [repository]

export const RepositoryTimelinePicture = () => (
  <div className="steps">
    <Row icon="file" words={text.files.read('game.js')} more={null} />
    <RepositoryWork records={records} live={false} busy />
  </div>
)

/** Render the actual usage card with consistent sample measurements above the ring. */
export const UsagePicture = () => (
  <div className="tour-usage">
    <div className="usage-card"><UsageCard m={sample} /></div>
    <div className="composer">
      <div className="box-row">
        <span className="space" />
        <span className="context-ring"><span className="icon-button"><Circle share={contextUsed(usage)!.share} /></span></span>
        <span className="box-button"><b>{sample.modelName}</b><Icon name="down" size={16} /></span>
      </div>
    </div>
  </div>
)
