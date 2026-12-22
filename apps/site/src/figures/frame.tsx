import type { JSX } from '@solidjs/web'
import { createSignal, onSettled, Show } from 'solid-js'

/** An SVG drawn at the width of its container, one unit to a pixel, so its text
 * keeps the page's sizes on a phone. It draws nothing while it has no width,
 * as inside a closed details. */
export function Plot(props: {
  label: string
  height: number
  children: (width: () => number) => JSX.Element
}) {
  let box!: HTMLDivElement
  const [width, setWidth] = createSignal(0)
  onSettled(() => {
    const observer = new ResizeObserver(([entry]) => setWidth(Math.floor(entry.contentRect.width)))
    observer.observe(box)
    return () => observer.disconnect()
  })
  return (
    <div class="plot" ref={box} style={{ 'min-block-size': `${props.height}px` }}>
      <Show when={width() > 0}>
        <svg width={width()} height={props.height} role="img" aria-label={props.label}>
          {props.children(width)}
        </svg>
      </Show>
    </div>
  )
}

/** Round values between `lo` and `hi`, about `n` of them. */
export function ticks(lo: number, hi: number, n: number): number[] {
  const raw = (hi - lo) / n
  const base = 10 ** Math.floor(Math.log10(raw))
  const size = raw / base
  const step = (size < 1.5 ? 1 : size < 3.5 ? 2 : size < 7.5 ? 5 : 10) * base
  const first = Math.ceil(lo / step)
  // Rounded, since a step below one multiplies to values like 0.6000000000000001.
  return Array.from({ length: Math.floor(hi / step) - first + 1 }, (_, i) =>
    Number(((first + i) * step).toPrecision(6)),
  )
}

/** The 1, 2 and 5 of each decade between `lo` and `hi`. */
export function logTicks(lo: number, hi: number): number[] {
  const first = Math.floor(Math.log10(lo))
  const decades = Math.ceil(Math.log10(hi)) - first + 1
  return Array.from({ length: decades }, (_, i) => first + i)
    .flatMap((decade) => [1, 2, 5].map((digit) => Number(`${digit}e${decade}`)))
    .filter((value) => value >= lo && value <= hi)
}
