import { Circle } from '../chat/ContextRing'
import { text } from '../text'
import { Icon } from '../ui/Icon'

const USED = 12_400
const LIMIT = 32_768

/** The end of the message box, with the ring and what it says when it is pointed at. */
export const Full = () => (
  <div className="composer tour-ring">
    <p>{text.usage.contextSummary(text.usage.amount(USED, true), LIMIT, Math.round((USED / LIMIT) * 100))}</p>
    <div className="box-row">
      <span className="space" />
      <span className="context-ring"><span className="icon-button"><Circle share={USED / LIMIT} /></span></span>
      <span className="box-button"><b>{text.tour.model}</b><Icon name="down" size={16} /></span>
    </div>
  </div>
)
