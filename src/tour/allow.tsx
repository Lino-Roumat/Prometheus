import { text } from '../text'
import { Icon } from '../ui/Icon'
import { Button } from '../ui/parts'

const t = text.box.readOnly

export const Allow = () => (
  <div className="composer">
    <div className="read-only">
      <Icon name="eye" size={16} />
      <span><b>{t.name}</b> {t.about}</span>
      <Button>{t.allow}</Button>
    </div>
    <div className="tour-typed">{text.tour.typed}</div>
  </div>
)
