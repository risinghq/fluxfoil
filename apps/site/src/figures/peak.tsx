import { For, Show } from 'solid-js'
import type { Line, Summed } from '../evaluation'
import { compact, counts, percent } from '../format'
import { Plot, ticks } from './frame'

const HEIGHT = 136
const TOP = 8
const BOTTOM = 112
const LEFT = 36
/** Room for half of a channel number at the edge. */
const RIGHT = 16

/** A peak with its net area, drawn when its counts are known. */
export function PeakFigure(props: { name: string; line: Line }) {
  const peak = () => props.line.peak
  const title = () => `${props.name} ${props.line.energy_kev.toFixed(1)} keV`
  const kept = () => props.line.coincidence && percent(props.line.coincidence.value, 1)
  const area = () => `${counts(peak().net)} ± ${counts(peak().net_sigma)} counts`

  return (
    <figure class="peak">
      <figcaption>
        <strong>{title()}</strong>
        <span>{area()}</span>
        <Show when={kept() !== percent(1, 1) && kept()}>
          <span>{kept()} left after summing</span>
        </Show>
      </figcaption>
      <Show when={peak().summed} fallback={<p class="note">The file gives this area.</p>}>
        {(summed) => <Counts label={`${title()}: ${area()}`} of={summed()} />}
      </Show>
    </figure>
  )
}

/** The counts around a peak and its continuum, with the summed region filled. */
function Counts(props: { label: string; of: Summed }) {
  const trace = () => props.of.trace
  const top = () => Math.max(...trace().counts)
  const y = (count: number) => BOTTOM - (count / top()) * (BOTTOM - TOP)
  return (
    <Plot height={HEIGHT} label={`${props.label} in channels ${props.of.region.join(' to ')}`}>
      {(width) => {
        // A channel's column is centred on its number.
        const x = (channel: number) =>
          LEFT +
          ((channel - trace().first + 0.5) / trace().counts.length) * (width() - LEFT - RIGHT)
        const steps = (first: number, values: number[]) =>
          values.map(
            (value, i) => `${x(first + i - 0.5)},${y(value)} ${x(first + i + 0.5)},${y(value)}`,
          )
        const region = () => {
          const [first, last] = props.of.region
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
            <polyline
              class="floor"
              points={steps(props.of.region[0], trace().continuum).join(' ')}
            />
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
  )
}
