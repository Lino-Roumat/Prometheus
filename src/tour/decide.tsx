import { text } from '../text'
import '../threads/threads.css'

const t = text.tour

const Line = ({ by, words }: { by: string; words: string }) => <p><span className="chip"><span>{by}</span></span><span>{words}</span></p>

export const Decide = () => (
  <>
    <div className="between"><span className="muted">{text.threads.wonders}</span><Line by={t.thread} words={t.asks} /></div>
    <div className="markdown">{t.called}</div>
  </>
)

export const Pass = () => (
  <>
    <div className="between"><Line by={text.threads.main} words={t.green} /></div>
    <div className="question"><div className="bubble">{t.question}</div></div>
  </>
)
