import { useNavigate } from '@solidjs/router'
import type { JSX } from '@solidjs/web'
import { flush, Show } from 'solid-js'
import { goTo } from './fields'
import { STEPS } from './nav'
import { Page } from './page'
import type { Step } from './problems'
import { broken, catalogue, check } from './session'

/** One step of a measurement. Its button goes on when nothing is missing. */
export function StepPage(props: {
  step: Step
  title: string
  lead: JSX.Element
  action?: string
  /** Runs in place of going to the next step. */
  onDone?: () => void
  children: JSX.Element
}) {
  const navigate = useNavigate()
  const at = () => STEPS.findIndex(([step]) => step === props.step)

  function submit(event: SubmitEvent) {
    event.preventDefault()
    const [first] = check(props.step)
    if (first) {
      flush()
      goTo(first.field)
    } else if (props.onDone) props.onDone()
    else navigate(`/${STEPS[at() + 1][0]}`)
  }

  return (
    <Page title={props.title} eyebrow={`Step ${at() + 1} of ${STEPS.length}`} lead={props.lead}>
      <Show
        when={catalogue()}
        fallback={
          <Show when={broken()}>
            <p class="problem" role="alert">
              The evaluation did not load. Check the connection and reload the page.
            </p>
          </Show>
        }
      >
        <form novalidate onSubmit={submit}>
          {props.children}
          <button class="primary">{props.action ?? 'Continue'}</button>
        </form>
      </Show>
    </Page>
  )
}
