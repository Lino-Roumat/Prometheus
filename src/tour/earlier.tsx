import { explain, text } from '../text'
import { Button } from '../ui/parts'

export const Earlier = () => (
  <div className="answer">
    <p>{explain({ code: 'cut_short' }).text}</p>
    <div className="earlier">
      <p className="note">{text.going.earlier}</p>
      <Button>{text.going.bringBack}</Button>
    </div>
  </div>
)
