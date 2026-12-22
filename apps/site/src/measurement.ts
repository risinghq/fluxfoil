/** A measurement as a person fills it in. Every value is the text of its field,
 * so a half-typed one survives. */

import { LANDMARKS } from './engine'
import { ambiguous, NUMBER, parse } from './number'

export interface Counting {
  spectrum: string
  /** These three are empty when the file gives them. */
  started: string
  live: string
  real: string
  lines: string
}

export interface Calibration extends Counting {
  nuclide: string
  activity: string
  activitySigma: string
  date: string
  degree: string
}

export interface Monitor extends Counting {
  name: string
  target: string
  mass: string
  massSigma: string
  composition: string
  density: string
  shape: string
  thickness: string
  diameter: string
  /** The two self-shielding factors, when the shape is `known`. */
  thermalFactor: string
  thermalFactorSigma: string
  resonanceFactor: string
  resonanceFactorSigma: string
  cover: Cover
  /** The cadmium transmission factor, under such a cover. */
  cadmium: string
  cadmiumSigma: string
}

export type Cover = '' | 'cadmium'

/** A nuclide whose data the person gives. */
export interface Nuclide {
  name: string
  element: string
  abundance: string
  abundanceSigma: string
  /** Which neutrons it reacts with. Each kind has fields of its own. */
  kind: 'slow' | 'fast'
  average: string
  averageSigma: string
  /** The cross section at some energies. */
  curve: string
  median: string
  thermal: string
  thermalSigma: string
  integral: string
  integralSigma: string
  energy: string
  energySigma: string
  westcott: string
  product: string
  halfLife: string
  halfLifeSigma: string
  lines: string
  resonances: string
}

export interface Element {
  symbol: string
  weight: string
  weightSigma: string
  density: string
  absorption: string
}

/** The germanium of the detector. Without the first three, coincidence summing
 * is left alone. */
export interface Crystal {
  diameter: string
  length: string
  distance: string
  deadLayer: string
  window: string
}

export const usesCrystal = ({ diameter, length, distance }: Crystal) =>
  [diameter, length, distance].some(Boolean)

export interface EnergyPoint {
  energy: string
  channel: string
}

export interface Measurement {
  name: string
  end: string
  duration: string
  unit: Unit
  alpha: string
  alphaSigma: string
  temperature: string
  /** Without channels, each file has its own scale. */
  points: EnergyPoint[]
  /** Channels on each side of a peak that give its continuum. */
  continuum: string
  crystal: Crystal
  calibration: Calibration
  monitors: Monitor[]
  nuclides: Nuclide[]
  elements: Element[]
}

export const UNITS = { seconds: 1, minutes: 60, hours: 3600 }
export type Unit = keyof typeof UNITS

const counting = (spectrum = ''): Counting => ({
  spectrum,
  started: '',
  live: '',
  real: '',
  lines: '',
})

export const blank = (): Measurement => ({
  name: '',
  end: '',
  duration: '',
  unit: 'minutes',
  alpha: '',
  alphaSigma: '',
  temperature: '',
  points: LANDMARKS.map((energy) => ({ energy: String(energy), channel: '' })),
  continuum: '',
  crystal: { diameter: '', length: '', distance: '', deadLayer: '', window: '' },
  calibration: {
    ...counting(),
    nuclide: 'Eu-152',
    activity: '',
    activitySigma: '',
    date: '',
    degree: '',
  },
  monitors: [],
  nuclides: [],
  elements: [],
})

export const newMonitor = (name: string, target: string, spectrum: string): Monitor => ({
  ...counting(spectrum),
  name,
  target,
  mass: '',
  massSigma: '',
  composition: '',
  density: '',
  shape: '',
  thickness: '',
  diameter: '',
  thermalFactor: '',
  thermalFactorSigma: '',
  resonanceFactor: '',
  resonanceFactorSigma: '',
  cover: '',
  cadmium: '',
  cadmiumSigma: '',
})

export const newNuclide = (): Nuclide => ({
  name: '',
  element: '',
  abundance: '',
  abundanceSigma: '',
  kind: 'slow',
  average: '',
  averageSigma: '',
  curve: '',
  median: '',
  thermal: '',
  thermalSigma: '',
  integral: '',
  integralSigma: '',
  energy: '',
  energySigma: '',
  westcott: '',
  product: '',
  halfLife: '',
  halfLifeSigma: '',
  lines: '',
  resonances: '',
})

export const newElement = (): Element => ({
  symbol: '',
  weight: '',
  weightSigma: '',
  density: '',
  absorption: '',
})

/** `Au 0.001`, or `Au 0.001 ± 0.00002`. */
const PART = new RegExp(String.raw`^([A-Z][a-z]?)\s+(${NUMBER})(?:\s*±\s*(${NUMBER}))?$`)
/** `4`, or `4+8` for the left and the right. */
const SIDES = String.raw`(\d+)(?:\s*\+\s*(\d+))?`
/** `411.8`, then any of ` in 817-830`, ` sides 4+8` and ` x 1.02 ± 0.01`. */
const LINE = new RegExp(
  String.raw`^(${NUMBER})(?:\s+in\s+(\d+)\s*[-–]\s*(\d+))?(?:\s+sides\s+${SIDES})?(?:\s*[x×*]\s*(${NUMBER})(?:\s*±\s*(${NUMBER}))?)?$`,
)
/** An energy and its photons per 100 decays: `1293.6 84.8 ± 1.2`. */
const GAMMA = new RegExp(String.raw`^(${NUMBER})\s+(${NUMBER})(?:\s*±\s*(${NUMBER}))?$`)
/** An energy in MeV and the cross section there in millibarn. */
const POINT = new RegExp(String.raw`^(${NUMBER})\s+(${NUMBER})$`)
/** Energy, spin factor, neutron width and capture width. */
const RESONANCE = new RegExp(
  `^${Array(4)
    .fill(`(${NUMBER})`)
    .join(String.raw`\s+`)}$`,
)

/** A comma between two digits is a decimal mark, and any other one separates. */
const items = (text: string) =>
  text
    .split(/;|,(?!\d)|(?<!\d),/)
    .map((item) => item.trim())
    .filter((item) => item !== '')

const matches = (text: string, form: RegExp) =>
  items(text).map((item) => {
    const match = form.exec(item)
    return match?.some((part) => part && ambiguous(part)) ? null : match
  })
export const readsAsSides = (text: string) => text === '' || sides(text) !== undefined
export const readsAsComposition = (text: string) => !matches(text, PART).includes(null)
export const readsAsLines = (text: string) => !matches(text, LINE).includes(null)
export const readsAsGammas = (text: string) =>
  items(text).length > 0 && !matches(text, GAMMA).includes(null)
/** Two points or more, from the lowest energy to the highest. */
export function readsAsCurve(text: string): boolean {
  const points = matches(text, POINT)
  const energies = points.map((point) => parse(point?.[1] ?? ''))
  const rising = energies.every((energy, i) => i === 0 || energy > energies[i - 1])
  return points.length !== 1 && !points.includes(null) && rising
}
export const readsAsResonances = (text: string) => !matches(text, RESONANCE).includes(null)

/** The measurement as the input file that docs/input.md describes. */
export function toToml(m: Measurement): string {
  const table = (header: string, rows: [string, string | undefined][]) =>
    [header, ...rows.filter(([, value]) => value).map(([key, value]) => `${key} = ${value}`)]
      .filter((line) => line !== '')
      .join('\n')
  const c = m.calibration
  const seconds = m.duration && String(parse(m.duration) * UNITS[m.unit])
  const points = m.points
    .filter((point) => point.energy && point.channel)
    .map((point) => `[${number(point.energy)}, ${number(point.channel)}]`)
  const source = [
    `nuclide = ${text(c.nuclide)}`,
    `activity_bq = ${measured(c.activity, c.activitySigma)}`,
    `date = ${c.date}`,
  ]
  const count = (of: Counting): [string, string | undefined][] => [
    ['spectrum', text(of.spectrum)],
    ['started', moment(of.started)],
    ['live', number(of.live)],
    ['real', number(of.real)],
    ['lines', lines(of.lines)],
  ]
  const tables = [
    table('', [['name', text(m.name)]]),
    table('[irradiation]', [
      ['end', moment(m.end)],
      ['seconds', seconds],
    ]),
    table('[flux]', [
      ['alpha', measured(m.alpha, m.alphaSigma)],
      ['neutron_temperature_k', number(m.temperature)],
    ]),
    table('[detector]', [
      ['energy_points', list(points)],
      ['continuum_channels', sides(m.continuum)],
    ]),
    ...(usesCrystal(m.crystal)
      ? [
          table('[detector.crystal]', [
            ['diameter_mm', number(m.crystal.diameter)],
            ['length_mm', number(m.crystal.length)],
            ['distance_mm', number(m.crystal.distance)],
            ['dead_layer_mm', number(m.crystal.deadLayer)],
            ['window_mm', number(m.crystal.window)],
          ]),
        ]
      : []),
    table('[detector.efficiency]', [
      ['source', `{ ${source.join(', ')} }`],
      ...count(c),
      ['degree', number(c.degree)],
    ]),
    ...m.monitors.map((monitor) =>
      table('[[monitor]]', [
        ['name', text(monitor.name)],
        ['target', text(monitor.target)],
        ...count(monitor),
        ['mass_mg', measured(monitor.mass, monitor.massSigma)],
        ['composition', composition(monitor.composition)],
        ['density', number(monitor.density)],
        ['shape', shaped(monitor) ? text(monitor.shape) : undefined],
        ['thickness_mm', monitor.shape === 'foil' ? number(monitor.thickness) : undefined],
        ['diameter_mm', shaped(monitor) ? number(monitor.diameter) : undefined],
        ['shielding', factors(monitor)],
        ['cadmium', monitor.cover && measured(monitor.cadmium, monitor.cadmiumSigma)],
      ]),
    ),
    ...m.nuclides.map((nuclide) =>
      table(`[target.${text(nuclide.name)}]`, [
        ['element', text(nuclide.element)],
        ['abundance', measured(nuclide.abundance, nuclide.abundanceSigma)],
        ...(nuclide.kind === 'fast' ? threshold(nuclide) : capture(nuclide)),
        ['product', text(nuclide.product)],
        ['half_life_s', measured(nuclide.halfLife, nuclide.halfLifeSigma)],
        ['lines', gammas(nuclide.lines)],
      ]),
    ),
    ...m.elements.map((element) =>
      table(`[element.${element.symbol}]`, [
        ['weight', measured(element.weight, element.weightSigma)],
        ['density', number(element.density)],
        ['absorption', number(element.absorption)],
      ]),
    ),
  ]
  return `${tables.join('\n\n')}\n`
}

const text = (value: string) => JSON.stringify(value)
const number = (value: string) => value && String(parse(value))
const measured = (value: string, sigma: string) =>
  sigma ? `[${number(value)}, ${number(sigma)}]` : number(value)
/** A date field leaves out seconds that are zero, and TOML asks for them. */
const moment = (value: string) => (value.length === 16 ? `${value}:00` : value)

const KNOWN = 'known'
const shaped = (monitor: Monitor) => monitor.shape !== '' && monitor.shape !== KNOWN

function factors(monitor: Monitor): string | undefined {
  if (monitor.shape !== KNOWN) return undefined
  const thermal = measured(monitor.thermalFactor, monitor.thermalFactorSigma)
  const resonance = measured(monitor.resonanceFactor, monitor.resonanceFactorSigma)
  return `{ thermal = ${thermal}, resonance = ${resonance} }`
}

const capture = (n: Nuclide): [string, string | undefined][] => [
  ['thermal', measured(n.thermal, n.thermalSigma)],
  ['integral', measured(n.integral, n.integralSigma)],
  ['effective_energy_ev', measured(n.energy, n.energySigma)],
  ['westcott', number(n.westcott)],
  ['resonances', resonances(n.resonances)],
]

const threshold = (n: Nuclide): [string, string | undefined][] => [
  ['average_mb', measured(n.average, n.averageSigma)],
  ['median_mev', number(n.median)],
  ['cross_section_mb', curve(n.curve)],
]

const curve = (value: string) =>
  list(
    matches(value, POINT)
      .filter((point) => point !== null)
      .map(([, energy, section]) => `[${number(energy)}, ${number(section)}]`),
  )

const list = (rows: string[]) => (rows.length > 0 ? `[${rows.join(', ')}]` : undefined)

const gammas = (value: string) =>
  list(
    matches(value, GAMMA)
      .filter((line) => line !== null)
      .map(
        ([, kev, percent, sigma]) =>
          `{ energy_kev = ${number(kev)}, percent = ${measured(percent, sigma)} }`,
      ),
  )

const resonances = (value: string) =>
  list(
    matches(value, RESONANCE)
      .filter((row) => row !== null)
      .map(
        ([, energy, spin, neutron, gamma]) =>
          `{ energy_ev = ${number(energy)}, spin_factor = ${number(spin)}, neutron_ev = ${number(neutron)}, gamma_ev = ${number(gamma)} }`,
      ),
  )

function composition(value: string): string | undefined {
  const parts = matches(value, PART).filter((part) => part !== null)
  if (parts.length === 0) return undefined
  return `{ ${parts.map(([, element, share, sigma]) => `${element} = ${measured(share, sigma)}`).join(', ')} }`
}

function sides(value: string): string | undefined {
  const match = new RegExp(`^${SIDES}$`).exec(value.trim())
  return match ? pairOfSides(match[1], match[2]) : undefined
}
const pairOfSides = (left: string, right?: string) => (right ? `[${left}, ${right}]` : left)

function lines(value: string): string | undefined {
  const line = ([, kev, first, last, left, right, factor, sigma]: RegExpExecArray) => {
    const more = [
      first && `region = [${first}, ${last}]`,
      left && `continuum = ${pairOfSides(left, right)}`,
      factor && `correction = ${measured(factor, sigma)}`,
    ].filter(Boolean)
    return more.length > 0 ? `{ ${[`kev = ${number(kev)}`, ...more].join(', ')} }` : number(kev)
  }
  return list(
    matches(value, LINE)
      .filter((match) => match !== null)
      .map(line),
  )
}

type Measured = number | [value: number, sigma: number]
type Sides = number | [left: number, right: number]

interface InputCounting {
  spectrum: string
  started?: string
  live?: number
  real?: number
  lines?: (
    number | { kev: number; region?: [number, number]; continuum?: Sides; correction?: Measured }
  )[]
}

/** An input file as JSON, with its dates as text. */
export interface Input {
  name: string
  irradiation: { end: string; seconds: number }
  flux?: { alpha?: Measured; neutron_temperature_k?: number }
  detector: {
    energy_points?: [energy: number, channel: number][]
    continuum_channels?: Sides
    crystal?: {
      diameter_mm: number
      length_mm: number
      distance_mm: number
      dead_layer_mm?: number
      window_mm?: number
    }
    efficiency: InputCounting & {
      source: { nuclide: string; activity_bq: Measured; date: string }
      degree?: number
    }
  }
  monitor: (InputCounting & {
    name: string
    target: string
    mass_mg: Measured
    composition?: Record<string, Measured>
    density?: number
    shape?: string
    thickness_mm?: number
    diameter_mm?: number
    shielding?: { thermal: Measured; resonance: Measured }
    cadmium?: Measured
  })[]
  target?: Record<
    string,
    {
      element: string
      abundance: Measured
      average_mb?: Measured
      median_mev?: number
      cross_section_mb?: [energy: number, section: number][]
      thermal?: Measured
      integral?: Measured
      effective_energy_ev?: Measured
      westcott?: number
      product: string
      half_life_s: Measured
      lines: { energy_kev: number; percent: Measured }[]
      resonances?: {
        energy_ev: number
        spin_factor: number
        neutron_ev: number
        gamma_ev: number
      }[]
    }
  >
  element?: Record<string, { weight: Measured; density: number; absorption: number }>
}

export function fromInput(input: Input): Measurement {
  const { source, degree, ...count } = input.detector.efficiency
  const [activity, activitySigma] = pair(source.activity_bq)
  const [alpha, alphaSigma] = pair(input.flux?.alpha)
  return {
    name: input.name,
    end: local(input.irradiation.end),
    ...duration(input.irradiation.seconds),
    alpha,
    alphaSigma,
    temperature: shown(input.flux?.neutron_temperature_k),
    points:
      input.detector.energy_points?.map(([energy, channel]) => ({
        energy: shown(energy),
        channel: shown(channel),
      })) ?? blank().points,
    continuum: besides(input.detector.continuum_channels),
    crystal: {
      diameter: shown(input.detector.crystal?.diameter_mm),
      length: shown(input.detector.crystal?.length_mm),
      distance: shown(input.detector.crystal?.distance_mm),
      deadLayer: shown(input.detector.crystal?.dead_layer_mm),
      window: shown(input.detector.crystal?.window_mm),
    },
    calibration: {
      ...fromCounting(count),
      nuclide: source.nuclide,
      activity,
      activitySigma,
      date: local(source.date).slice(0, 10),
      degree: shown(degree),
    },
    monitors: input.monitor.map((monitor) => {
      const [mass, massSigma] = pair(monitor.mass_mg)
      const [thermalFactor, thermalFactorSigma] = pair(monitor.shielding?.thermal)
      const [resonanceFactor, resonanceFactorSigma] = pair(monitor.shielding?.resonance)
      const [cadmium, cadmiumSigma] = pair(monitor.cadmium)
      return {
        ...fromCounting(monitor),
        name: monitor.name,
        target: monitor.target,
        mass,
        massSigma,
        composition: Object.entries(monitor.composition ?? {})
          .map(([element, share]) => `${element} ${written(share)}`)
          .join(', '),
        density: shown(monitor.density),
        shape: monitor.shielding ? KNOWN : (monitor.shape ?? ''),
        thickness: shown(monitor.thickness_mm),
        diameter: shown(monitor.diameter_mm),
        thermalFactor,
        thermalFactorSigma,
        resonanceFactor,
        resonanceFactorSigma,
        cover: monitor.cadmium === undefined ? '' : 'cadmium',
        cadmium,
        cadmiumSigma,
      }
    }),
    nuclides: Object.entries(input.target ?? {}).map(([name, own]) => {
      const [abundance, abundanceSigma] = pair(own.abundance)
      const [average, averageSigma] = pair(own.average_mb)
      const [thermal, thermalSigma] = pair(own.thermal)
      const [integral, integralSigma] = pair(own.integral)
      const [energy, energySigma] = pair(own.effective_energy_ev)
      const [halfLife, halfLifeSigma] = pair(own.half_life_s)
      return {
        name,
        element: own.element,
        abundance,
        abundanceSigma,
        kind: own.average_mb === undefined ? 'slow' : 'fast',
        average,
        averageSigma,
        curve: (own.cross_section_mb ?? []).map((point) => point.join(' ')).join(', '),
        median: shown(own.median_mev),
        thermal,
        thermalSigma,
        integral,
        integralSigma,
        energy,
        energySigma,
        westcott: shown(own.westcott),
        product: own.product,
        halfLife,
        halfLifeSigma,
        lines: own.lines.map((l) => `${l.energy_kev} ${written(l.percent)}`).join(', '),
        resonances: (own.resonances ?? [])
          .map((r) => [r.energy_ev, r.spin_factor, r.neutron_ev, r.gamma_ev].join(' '))
          .join(', '),
      }
    }),
    elements: Object.entries(input.element ?? {}).map(([symbol, own]) => {
      const [weight, weightSigma] = pair(own.weight)
      return {
        symbol,
        weight,
        weightSigma,
        density: shown(own.density),
        absorption: shown(own.absorption),
      }
    }),
  }
}

const shown = (value?: number) => (value === undefined ? '' : String(value))

const pair = (value?: Measured): [string, string] =>
  Array.isArray(value) ? [shown(value[0]), shown(value[1])] : [shown(value), '']

const besides = (sides?: Sides) => (Array.isArray(sides) ? sides.join('+') : shown(sides))

const written = (value: Measured) => pair(value).filter(Boolean).join(' ± ')

const fromCounting = (count: InputCounting): Counting => ({
  spectrum: count.spectrum,
  started: count.started === undefined ? '' : local(count.started),
  live: shown(count.live),
  real: shown(count.real),
  lines: (count.lines ?? [])
    .map((line) => {
      if (typeof line === 'number') return shown(line)
      const region = line.region ? ` in ${line.region.join('-')}` : ''
      const continuum = line.continuum === undefined ? '' : ` sides ${besides(line.continuum)}`
      const correction = line.correction === undefined ? '' : ` x ${written(line.correction)}`
      return `${line.kev}${region}${continuum}${correction}`
    })
    .join(', '),
})

function duration(seconds: number): { duration: string; unit: Unit } {
  const unit = (['hours', 'minutes'] as const).find((unit) => seconds % UNITS[unit] === 0)
  return { duration: shown(seconds / UNITS[unit ?? 'seconds']), unit: unit ?? 'seconds' }
}

/** A date for a date field, which holds no UTC offset. An input file has an
 * offset on every date or on none, so reading them all in UTC keeps the times
 * between them. */
function local(date: string): string {
  if (date.length === 10) return `${date}T00:00:00`
  return /(Z|[+-]\d\d:\d\d)$/i.test(date) ? new Date(date).toISOString().slice(0, 19) : date
}
