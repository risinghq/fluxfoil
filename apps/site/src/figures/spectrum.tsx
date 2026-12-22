import { createSignal, For, Show } from 'solid-js'
import { compact } from '../format'
import { Plot, ticks } from './frame'

const HEIGHT = 240
const TOP = 28
const BOTTOM = 206
const LEFT = 40
const RIGHT = 12
/** How far from the pointer a click looks for the top of a peak, in pixels. */
const REACH = 6

export interface Mark {
  channel: number
  label: string
}

/** A whole spectrum on a logarithmic scale. With `onPick`, a click hands over the
 * channel of the highest count near it. */
export function SpectrumFigure(props: {
  label: string
  counts: number[]
  marks: Mark[]
  onPick?: (channel: number) => void
}) {
  const [pointed, setPointed] = createSignal<number>()
  const top = () => 1.5 * Math.max(10, ...props.counts)
  const y = (count: number) =>
    BOTTOM - (Math.log(Math.max(count, 1)) / Math.log(top())) * (BOTTOM - TOP)
  const decades = () => Array.from({ length: Math.floor(Math.log10(top())) + 1 }, (_, i) => 10 ** i)

  return (
    <div class="spectrum">
      <Plot height={HEIGHT} label={props.label}>
        {(width) => {
          const span = () => width() - LEFT - RIGHT
          const x = (channel: number) => LEFT + ((channel - 0.5) / props.counts.length) * span()
          const channelAt = (event: MouseEvent & { currentTarget: SVGElement }) => {
            const across = event.clientX - event.currentTarget.getBoundingClientRect().left
            return Math.round(((across - LEFT) / span()) * props.counts.length + 0.5)
          }
          const highest = (near: number) => {
            const reach = Math.ceil((REACH / span()) * props.counts.length)
            const first = Math.max(1, near - reach)
            const around = props.counts.slice(first - 1, near + reach)
            return first + around.indexOf(Math.max(...around))
          }
          // One point per pixel, at the highest of the channels it covers.
          const trace = () => {
            const perPixel = Math.max(1, props.counts.length / span())
            return Array.from({ length: Math.floor(props.counts.length / perPixel) }, (_, i) => {
              const covered = props.counts.slice(
                Math.floor(i * perPixel),
                Math.floor((i + 1) * perPixel),
              )
              return `${x((i + 0.5) * perPixel + 0.5)},${y(Math.max(...covered))}`
            }).join(' ')
          }
          return (
            <g>
              <For each={decades()}>
                {(count) => (
                  <>
                    <line class="grid" x1={LEFT} x2={width() - RIGHT} y1={y(count)} y2={y(count)} />
                    <text x={LEFT - 6} y={y(count)} dy="0.32em" text-anchor="end">
                      {compact(count)}
                    </text>
                  </>
                )}
              </For>
              <polyline class="counts" points={trace()} />
              <Show when={pointed()}>
                {(channel) => (
                  <line class="pointed" x1={x(channel())} x2={x(channel())} y1={TOP} y2={BOTTOM} />
                )}
              </Show>
              <For each={props.marks}>
                {(mark) => (
                  <>
                    <line
                      class="mark"
                      x1={x(mark.channel)}
                      x2={x(mark.channel)}
                      y1={TOP - 6}
                      y2={BOTTOM}
                    />
                    <text
                      class="name"
                      x={Math.min(Math.max(x(mark.channel), LEFT + 20), width() - 28)}
                      y={TOP - 12}
                      text-anchor="middle"
                    >
                      {mark.label}
                    </text>
                  </>
                )}
              </For>
              <For each={ticks(1, props.counts.length, 5)}>
                {(channel) => (
                  <text x={x(channel)} y={BOTTOM + 18} text-anchor="middle">
                    {channel}
                  </text>
                )}
              </For>
              <Show when={props.onPick}>
                <rect
                  class="target"
                  x="0"
                  y="0"
                  width={width()}
                  height={BOTTOM}
                  onPointerMove={(event) =>
                    setPointed(highest(clamp(channelAt(event), props.counts.length)))
                  }
                  onPointerLeave={() => setPointed(undefined)}
                  onClick={(event) =>
                    props.onPick?.(highest(clamp(channelAt(event), props.counts.length)))
                  }
                />
              </Show>
            </g>
          )
        }}
      </Plot>
    </div>
  )
}

const clamp = (channel: number, last: number) => Math.min(Math.max(channel, 1), last)
