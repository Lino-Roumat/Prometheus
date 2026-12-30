import { CodeView } from '../panel/CodeView'
import { text } from '../text'
import { Pick } from '../ui/parts'

const { view, views, line } = text.panel
const { boatPage } = text.tour

/** A page while it is written, as the side panel shows it. */
export const Building = () => (
  <>
    <div className="panel-ways">
      <Pick label={view} value="code" options={[['page', views.page], ['code', views.code]]} onPick={() => undefined} />
      <small>{line(boatPage.split('\n').length)}</small>
    </div>
    <CodeView code={boatPage} language="html" live={false} />
  </>
)
