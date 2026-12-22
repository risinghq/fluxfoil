import { For } from 'solid-js'
import type { FastSpectrum, Group } from '../evaluation'
import { signed } from '../format'
import { logTicks, Plot } from './frame'

const HEIGHT = 300
const LEFT = 44
const RIGHT = 12
const TOP = 26
const BOTTOM = 256
/** Decades shown below the highest group. */
const DEPTH = 4

/** The flux per unit lethargy in each energy group, with its uncertainty and
 * the fission spectrum it started from. */
export function FastFigure(props: { spectrum: FastSpectrum }) {
  const groups = () => props.spectrum.groups
  const low = () => groups()[0].low_mev
  const high = () => groups().at(-1)!.high_mev
  const density = (group: Group, flux: number) => flux / Math.log(group.high_mev / group.low_mev)
  const highest = (group: Group) =>
    density(group, Math.max(group.flux.value + group.flux.sigma, group.fission))
  const top = () => 1.3 * Math.max(...groups().map(highest))
  const floor = () => top() / 10 ** DEPTH
  const y = (value: number) =>
    TOP + (Math.log10(top() / Math.max(value, floor())) / DEPTH) * (BOTTOM - TOP)
  const decades = () => {
    const first = Math.ceil(Math.log10(floor()))
    return Array.from({ length: DEPTH }, (_, i) => first + i)
  }
  return (
    <Plot
      height={HEIGHT}
      label={`Fast flux per unit lethargy in ${groups().length} energy groups, beside a fission spectrum`}
    >
      {(width) => {
        const x = (energy: number) =>
          LEFT + (Math.log(energy / low()) / Math.log(high() / low())) * (width() - LEFT - RIGHT)
        const steps = (flux: (group: Group) => number) =>
          groups().flatMap((group) => {
            const level = y(density(group, flux(group)))
            return [`${x(group.low_mev)},${level}`, `${x(group.high_mev)},${level}`]
          })
        const band = () => [
          ...steps(({ flux }) => flux.value + flux.sigma),
          ...steps(({ flux }) => flux.value - flux.sigma).reverse(),
        ]
        return (
          <>
            <text x="0" y="10">
              Flux per unit lethargy (cm⁻² s⁻¹)
            </text>
            <For each={decades()}>
              {(power) => (
                <>
                  <line
                    class="grid"
                    x1={LEFT}
                    x2={width() - RIGHT}
                    y1={y(10 ** power)}
                    y2={y(10 ** power)}
                  />
                  <text x={LEFT - 8} y={y(10 ** power)} dy="0.32em" text-anchor="end">
                    10
                    <tspan dy="-0.5em" font-size="0.75em">
                      {signed(String(power))}
                    </tspan>
                  </text>
                </>
              )}
            </For>
            <polygon class="fill" points={band().join(' ')} />
            <polyline class="reference" points={steps((group) => group.fission).join(' ')} />
            <polyline class="curve" points={steps(({ flux }) => flux.value).join(' ')} />
            <line class="axis" x1={LEFT} x2={width() - RIGHT} y1={BOTTOM} y2={BOTTOM} />
            <For each={logTicks(low(), high())}>
              {(energy) => (
                <text x={x(energy)} y={BOTTOM + 18} text-anchor="middle">
                  {energy}
                </text>
              )}
            </For>
            <text x={width() - RIGHT} y={HEIGHT - 4} text-anchor="end">
              Neutron energy (MeV)
            </text>
          </>
        )
      }}
    </Plot>
  )
}
