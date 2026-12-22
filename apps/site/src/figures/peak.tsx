import { For } from 'solid-js'
import type { Peak } from '../evaluation'
import { compact, counts } from '../format'
import { Plot, ticks } from './frame'

const HEIGHT = 136
const TOP = 8
const BOTTOM = 112
const LEFT = 36
/** Room for half of a channel number at the edge. */
const RIGHT = 16

/** A peak's counts above its continuum, with the summed region filled. */
export function PeakFigure(props: { name: string; energy: number; peak: Peak }) {
  const trace = () => props.peak.trace
  const top = () => Math.max(...trace().counts)
  const y = (count: number) => BOTTOM - (count / top()) * (BOTTOM - TOP)
  const title = () => `${props.name} ${props.energy.toFixed(1)} keV`
  const area = () => `${counts(props.peak.net)} ± ${counts(props.peak.net_sigma)} counts`

  return (
    <figure class="peak">
      <figcaption>
        <strong>{title()}</strong>
        <span>{area()}</span>
      </figcaption>
      <Plot
        height={HEIGHT}
        label={`${title()}: ${area()} in channels ${props.peak.region.join(' to ')}`}
      >
        {(width) => {
          // A channel's column is centred on its number.
          const x = (channel: number) =>
            LEFT + ((channel - trace().first + 0.5) / trace().counts.length) * (width() - LEFT - RIGHT)
          const steps = (first: number, values: number[]) =>
            values.map((value, i) => `${x(first + i - 0.5)},${y(value)} ${x(first + i + 0.5)},${y(value)}`)
          const region = () => {
            const [first, last] = props.peak.region
            const inside = trace().counts.slice(first - trace().first, last - trace().first + 1)
            const floor = steps(first, trace().continuum).join(' ').split(' ').reverse()
            return [...steps(first, inside), ...floor].join(' ')
          }
          return (
            <>
              <For each={ticks(0, top(), 3)}>
                {(count) => (
                  <>
                    <line class="grid" x1={LEFT} x2={width() - RIGHT} y1={y(count)} y2={y(count)} />
                    <text x={LEFT - 6} y={y(count)} dy="0.32em" text-anchor="end">
                      {compact(count)}
                    </text>
                  </>
                )}
              </For>
              <polygon class="fill" points={region()} />
              <polyline class="floor" points={steps(props.peak.region[0], trace().continuum).join(' ')} />
              <polyline class="counts" points={steps(trace().first, trace().counts).join(' ')} />
              <For each={ticks(trace().first, trace().first + trace().counts.length - 1, 3)}>
                {(channel) => (
                  <text x={x(channel)} y={HEIGHT - 6} text-anchor="middle">
                    {channel}
                  </text>
                )}
              </For>
            </>
          )
        }}
      </Plot>
    </figure>
  )
}
