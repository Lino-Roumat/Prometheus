import { text } from '../text'
import '../threads/threads.css'

const t = text.tour

export const Found = () => (
  <>
    <div className="question"><div className="bubble">{t.question}</div></div>
    <div className="back-from">
      <span className="muted">{text.threads.found}</span>
      <span className="chip"><span>{t.heroes}</span></span>
    </div>
    <div className="markdown">{t.colour}</div>
  </>
)
