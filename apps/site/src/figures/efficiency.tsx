import { For } from 'solid-js'
import type { Efficiency } from '../evaluation'
import { percent, signed } from '../format'
import { logTicks, Plot, ticks } from './frame'

const HEIGHT = 380
const LEFT = 52
const RIGHT = 12
/** Top and bottom of the curve's panel and of the deviations' panel. */
const CURVE = [24, 220]
const DEVIATIONS = [262, 336]

export function EfficiencyFigure(props: { efficiency: Efficiency }) {
  const curve = () => props.efficiency.curve
  const points = () => props.efficiency.points
  const worst = () => Math.max(...points().map((p) => Math.abs(p.deviation)))
  const reach = () =>
    1.15 * Math.max(...points().map((p) => Math.abs(p.deviation) + p.deviation_sigma))

  const log =
    ([lo, hi]: number[], [from, to]: number[]) =>
    (value: number) =>
      from + (Math.log(value / lo) / Math.log(hi / lo)) * (to - from)
  const energies = () => [0.9 * curve()[0].energy_kev, 1.1 * curve().at(-1)!.energy_kev]
  const efficiencies = () => {
    const all = [
      ...curve().flatMap(({ efficiency: { value, sigma } }) => [value - sigma, value + sigma]),
      ...points().map((p) => p.efficiency),
    ].filter((value) => value > 0)
    return [0.9 * Math.min(...all), 1.1 * Math.max(...all)]
  }
  const y = (efficiency: number) =>
    log(efficiencies(), [CURVE[1], CURVE[0]])(Math.max(efficiency, efficiencies()[0]))
  const off = (deviation: number) => {
    const [top, bottom] = DEVIATIONS
    return (top + bottom) / 2 - ((deviation / reach()) * (bottom - top)) / 2
  }

  return (
    <figure>
      <figcaption>
        <strong>The curve passes within {percent(worst(), 1)} of every line of the source</strong>
      </figcaption>
      <Plot
        height={HEIGHT}
        label={`Detector efficiency against energy, a curve of degree ${props.efficiency.degree} through ${points().length} lines`}
      >
        {(width) => {
          const x = (energy: number) => log(energies(), [LEFT, width() - RIGHT])(energy)
          const along = (value: (at: { value: number; sigma: number }) => number) =>
            curve().map((at) => `${x(at.energy_kev)},${y(value(at.efficiency))}`)
          return (
            <>
              <text x="0" y="10">
                Counts per photon
              </text>
              <For each={logTicks(efficiencies()[0], efficiencies()[1])}>
                {(value) => (
                  <>
                    <line class="grid" x1={LEFT} x2={width() - RIGHT} y1={y(value)} y2={y(value)} />
                    <text x={LEFT - 8} y={y(value)} dy="0.32em" text-anchor="end">
                      {value}
                    </text>
                  </>
                )}
              </For>
              <polygon
                class="fill"
                points={[
                  ...along((e) => e.value + e.sigma),
                  ...along((e) => e.value - e.sigma).reverse(),
                ].join(' ')}
              />
              <polyline class="curve" points={along((e) => e.value).join(' ')} />
              <For each={points()}>
                {(p) => <circle class="point" cx={x(p.energy_kev)} cy={y(p.efficiency)} r="3.5" />}
              </For>

              <text x="0" y={DEVIATIONS[0] - 12}>
                Deviation from the curve (%)
              </text>
              <For each={ticks(-reach(), reach(), 3)}>
                {(value) => (
                  <>
                    <line
                      class="grid"
                      x1={LEFT}
                      x2={width() - RIGHT}
                      y1={off(value)}
                      y2={off(value)}
                    />
                    <text x={LEFT - 8} y={off(value)} dy="0.32em" text-anchor="end">
                      {signed(String(Number((100 * value).toPrecision(6))))}
                    </text>
                  </>
                )}
              </For>
              <For each={points()}>
                {(p) => (
                  <>
                    <line
                      class="error-bar"
                      x1={x(p.energy_kev)}
                      x2={x(p.energy_kev)}
                      y1={off(p.deviation - p.deviation_sigma)}
                      y2={off(p.deviation + p.deviation_sigma)}
                    />
                    <circle class="point" cx={x(p.energy_kev)} cy={off(p.deviation)} r="3.5" />
                  </>
                )}
              </For>

              <For each={logTicks(energies()[0], energies()[1])}>
                {(energy) => (
                  <text x={x(energy)} y={DEVIATIONS[1] + 18} text-anchor="middle">
                    {energy}
                  </text>
                )}
              </For>
              <text x={width() - RIGHT} y={HEIGHT - 6} text-anchor="end">
                Energy (keV)
              </text>
            </>
          )
        }}
      </Plot>
    </figure>
  )
}
