import { useLocation, useNavigate } from '@solidjs/router'
import { For, Show } from 'solid-js'
import { Brand } from './brand'
import type { Step } from './problems'
import { done, result } from './session'

const SOURCE = 'https://github.com/risinghq/fluxfoil'

const RESULT = [
  ['/flux', 'Flux'],
  ['/peaks', 'Peaks and rates'],
  ['/efficiency', 'Detector efficiency'],
]

export const STEPS: [step: Step, title: string][] = [
  ['spectra', 'Spectra'],
  ['irradiation', 'Irradiation'],
  ['detector', 'Detector'],
  ['monitors', 'Monitors'],
]

const resultTitle = () => (result().own ? 'Your result' : 'Example result')
const stepsTitle = 'Your measurement'

export function Bar() {
  return (
    <header class="bar">
      <Brand product="fluxfoil" />
      <nav aria-label="Project">
        <a href={`${SOURCE}/blob/master/docs/theory.md`}>Method</a>
        <a href={SOURCE}>Source</a>
      </nav>
    </header>
  )
}

export function Sidebar() {
  const location = useLocation()
  const navigate = useNavigate()
  const current = (path: string) => (location.pathname === path ? 'page' : undefined)
  return (
    <div class="sidebar">
      <nav class="pages" aria-label="Pages">
        <a href="/" aria-current={current('/')}>
          Introduction
        </a>
        <p id="result-pages">{resultTitle()}</p>
        <ul aria-labelledby="result-pages">
          <For each={RESULT}>
            {([path, title]) => (
              <li>
                <a href={path} aria-current={current(path)}>
                  {title}
                </a>
              </li>
            )}
          </For>
        </ul>
        <p id="step-pages">{stepsTitle}</p>
        <ol aria-labelledby="step-pages">
          <For each={STEPS}>
            {([step, title]) => (
              <li>
                <a href={`/${step}`} aria-current={current(`/${step}`)}>
                  {title}
                  <Show when={done(step)}>
                    <Check />
                  </Show>
                </a>
              </li>
            )}
          </For>
        </ol>
      </nav>
      <select
        class="pick"
        aria-label="Page"
        value={location.pathname}
        onChange={(event) => navigate(event.currentTarget.value)}
      >
        <option value="/">Introduction</option>
        <optgroup label={resultTitle()}>
          <For each={RESULT}>{([path, title]) => <option value={path}>{title}</option>}</For>
        </optgroup>
        <optgroup label={stepsTitle}>
          <For each={STEPS}>
            {([step, title]) => (
              <option value={`/${step}`}>{done(step) ? `${title} ✓` : title}</option>
            )}
          </For>
        </optgroup>
      </select>
    </div>
  )
}

function Check() {
  return (
    <svg class="check" viewBox="0 0 16 16" role="img" aria-label="Done">
      <circle cx="8" cy="8" r="8" />
      <path d="M5 8.2l2 2 4-4.4" />
    </svg>
  )
}
