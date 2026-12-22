import { For } from 'solid-js'
import type { Flux } from '../evaluation'
import { signed } from '../format'
import { Plot } from './frame'

/** Thermal energy at 293.59 K, in eV. */
const ROOM = 0.0253
/** Where the epithermal flux begins, in eV. docs/theory.md has the convention. */
const CUTOFF = 0.55
const ENERGIES = [1e-3, 1e5]
/** Decades shown below the highest point. */
const DEPTH = 3
const LEFT = 40
const RIGHT = 8
const TOP = 30

/** Both fluxes per unit lethargy against neutron energy: a Maxwellian at room
 * temperature, and the 1/E^(1+alpha) shape above the cutoff. */
export function NeutronFigure(props: { flux: Flux; height?: number; plain?: boolean }) {
  const height = () => props.height ?? 300
  const bottom = () => height() - (props.plain ? 24 : 46)
  const left = () => (props.plain ? 0 : LEFT)

  const thermal = (energy: number) => {
    const reduced = energy / ROOM
    return (2 / Math.sqrt(Math.PI)) * props.flux.thermal.value * reduced ** 2 * Math.exp(-reduced)
  }
  const epithermal = (energy: number) =>
    props.flux.epithermal.value * energy ** -props.flux.alpha.value
  const top = () => 1.6 * Math.max(thermal(2 * ROOM), epithermal(CUTOFF), epithermal(ENERGIES[1]))
  const floor = () => top() / 10 ** DEPTH
  const y = (value: number) =>
    TOP + (Math.log10(top() / Math.max(value, floor())) / DEPTH) * (bottom() - TOP)

  return (
    <Plot
      height={height()}
      label="Thermal and epithermal neutron flux per unit lethargy against energy"
    >
      {(width) => {
        const [low, high] = ENERGIES
        const span = () => width() - left() - RIGHT
        const x = (energy: number) =>
          left() + (Math.log(energy / low) / Math.log(high / low)) * span()
        const curve = (from: number, to: number, value: (energy: number) => number) =>
          Array.from({ length: 121 }, (_, i) => from * (to / from) ** (i / 120))
            .filter((energy) => value(energy) >= floor())
            .map((energy) => `${x(energy)},${y(value(energy))}`)
        const area = (points: string[]) =>
          [`${points[0].split(',')[0]},${bottom()}`, ...points, `${points.at(-1)!.split(',')[0]},${bottom()}`].join(' ')
        const slow = () => curve(low, CUTOFF, thermal)
        const fast = () => curve(CUTOFF, high, epithermal)
        const decades = () => {
          const first = Math.ceil(Math.log10(floor()))
          return Array.from({ length: DEPTH }, (_, i) => first + i)
        }
        const energies: [number, string][] = [
          [1e-2, '0.01 eV'],
          [1, '1 eV'],
          [1e2, '100 eV'],
          [1e4, '10 keV'],
        ]
        return (
          <>
            <For each={props.plain ? [] : decades()}>
              {(power) => (
                <>
                  <line class="grid" x1={left()} x2={width() - RIGHT} y1={y(10 ** power)} y2={y(10 ** power)} />
                  <text x={left() - 8} y={y(10 ** power)} dy="0.32em" text-anchor="end">
                    10
                    <tspan dy="-0.5em" font-size="0.75em">
                      {signed(String(power))}
                    </tspan>
                  </text>
                </>
              )}
            </For>
            <polygon class="fill" points={area(slow())} />
            <polyline class="curve" points={slow().join(' ')} />
            <polygon class="fill" points={area(fast())} />
            <polyline class="curve" points={fast().join(' ')} />
            <text class="name" x={x(2 * ROOM)} y={y(thermal(2 * ROOM)) - 10} text-anchor="middle">
              Thermal
            </text>
            <text
              class="name"
              x={x(Math.sqrt(CUTOFF * high))}
              y={y(epithermal(Math.sqrt(CUTOFF * high))) - 10}
              text-anchor="middle"
            >
              Epithermal
            </text>
            <line class="axis" x1={left()} x2={width() - RIGHT} y1={bottom()} y2={bottom()} />
            <For each={props.plain ? [] : energies}>
              {([energy, label]) => (
                <text x={x(energy)} y={bottom() + 18} text-anchor="middle">
                  {label}
                </text>
              )}
            </For>
            <text x={props.plain ? width() / 2 : width() - RIGHT} y={height() - 4} text-anchor={props.plain ? 'middle' : 'end'}>
              Neutron energy
            </text>
            <text x="0" y="10">
              {props.plain ? '' : 'Flux per unit lethargy (cm⁻² s⁻¹)'}
            </text>
          </>
        )
      }}
    </Plot>
  )
}
