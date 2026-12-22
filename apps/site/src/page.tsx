import type { JSX } from '@solidjs/web'
import { onSettled, Show } from 'solid-js'
import { figure, signed } from './format'
import type { Uncertain } from './evaluation'
import { result, showExample, stale } from './session'

export function Page(props: {
  title: string
  /** Where the page stands in a series. */
  eyebrow?: string
  lead?: JSX.Element
  children: JSX.Element
}) {
  onSettled(() => {
    document.title = `${props.title} · fluxfoil`
  })
  return (
    <article>
      <Show when={props.eyebrow}>
        <p class="eyebrow">{props.eyebrow}</p>
      </Show>
      <h1>{props.title}</h1>
      <Show when={props.lead}>
        <p class="lead">{props.lead}</p>
      </Show>
      {props.children}
    </article>
  )
}

/** Says whose result the page shows, when that is not plain. */
export function Provenance() {
  return (
    <Show
      when={result().own}
      fallback={
        <p class="notice">
          This is an example with computed spectra. <a href="/spectra">Use your own</a>
        </p>
      }
    >
      <div role="status">
        <Show when={stale()}>
          <p class="notice">
            Your measurement has changed since this result.{' '}
            <a href="/monitors">Find the flux again</a>
          </p>
        </Show>
      </div>
    </Show>
  )
}

export function Onward(props: { href: string; title: string; children: string }) {
  return (
    <a class="onward" href={props.href}>
      <span>{props.children}</span>
      {props.title}
    </a>
  )
}

export function BackToExample() {
  return (
    <button type="button" onClick={showExample}>
      Show the example
    </button>
  )
}

export function Quantity(props: { of: Uncertain }) {
  const parts = () => figure(props.of)
  return (
    <>
      {parts().text}
      <Show when={parts().power !== undefined}>
        {' × 10'}
        <sup>{signed(String(parts().power))}</sup>
      </Show>
    </>
  )
}
