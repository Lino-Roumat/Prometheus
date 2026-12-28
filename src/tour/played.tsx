import '../eyes/eyes.css'
import { Picture } from '../games/NewGame'
import '../steps/steps.css'
import { text } from '../text'
import { Icon, type IconName } from '../ui/Icon'

const t = text.tour

const Line = ({ icon, words }: { icon: IconName; words: string }) => <div className="step"><Icon name={icon} /><span>{words}</span></div>

/** The steps of an answer whose game was repaired. */
export const Played = () => (
  <div className="steps">
    <Line icon="close" words={text.eyes.broken(t.dungeon, 1)} />
    <div className="step-more">{t.unread}</div>
    <Line icon="eye" words={text.eyes.played(t.dungeon)} />
  </div>
)

export const Shots = () => (
  <div className="steps">
    <Line icon="eye" words={text.eyes.played(t.dungeon)} />
    <div className="step-more"><div className="shots"><Picture kind="above" /><Picture kind="above" steps={2} /></div></div>
  </div>
)
