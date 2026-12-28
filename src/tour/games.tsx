import { Picture } from '../games/NewGame'
import { text } from '../text'
import { Button } from '../ui/parts'

const t = text.games

/** What appears over a game once a slider was moved. */
export const Sliders = () => (
  <div className="tour-game">
    <div className="panel-note"><span>{t.tried([t.one('speed', 260), t.one('jump', 600)].join(', '))}</span><Button>{t.keep}</Button></div>
    <Picture kind="jump" />
  </div>
)

export const Coach = () => (
  <div className="tour-game">
    <Picture kind="above" />
    <div className="composer"><div className="tour-typed">{text.tour.frog}</div></div>
  </div>
)
