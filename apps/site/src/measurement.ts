/** A measurement as a person fills it in. Every value is the text of its field,
 * so a half-typed one survives. */

export interface Counting {
  spectrum: string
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
}

/** A nuclide whose data the person gives. */
export interface Nuclide {
  name: string
  element: string
  abundance: string
  abundanceSigma: string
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
  points: EnergyPoint[]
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

/** Three strong lines of Eu-152 that span its spectrum. */
const POINTS = ['121.78', '344.28', '1408.01']

export const blank = (): Measurement => ({
  name: '',
  end: '',
  duration: '',
  unit: 'minutes',
  alpha: '',
  alphaSigma: '',
  temperature: '',
  points: POINTS.map((energy) => ({ energy, channel: '' })),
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
})

export const newNuclide = (): Nuclide => ({
  name: '',
  element: '',
  abundance: '',
  abundanceSigma: '',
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

const NUMBER = String.raw`\d*\.?\d+(?:[eE][+-]?\d+)?`
/** `Au 0.001`, or `Au 0.001 ± 0.00002`. */
const PART = new RegExp(String.raw`^([A-Z][a-z]?)\s+(${NUMBER})(?:\s*±\s*(${NUMBER}))?$`)
/** `411.8`, with ` in 817-830`, ` x 1.02 ± 0.01` or both after it. */
const LINE = new RegExp(
  String.raw`^(${NUMBER})(?:\s+in\s+(\d+)\s*[-–]\s*(\d+))?(?:\s*[x×*]\s*(${NUMBER})(?:\s*±\s*(${NUMBER}))?)?$`,
)
/** An energy and its photons per 100 decays: `1293.6 84.8 ± 1.2`. */
const GAMMA = new RegExp(String.raw`^(${NUMBER})\s+(${NUMBER})(?:\s*±\s*(${NUMBER}))?$`)
/** Energy, spin factor, neutron width and capture width. */
const RESONANCE = new RegExp(`^${Array(4).fill(`(${NUMBER})`).join(String.raw`\s+`)}$`)

const items = (text: string) =>
  text
    .split(',')
    .map((item) => item.trim())
    .filter((item) => item !== '')

const matches = (text: string, form: RegExp) => items(text).map((item) => form.exec(item))
export const readsAsComposition = (text: string) => !matches(text, PART).includes(null)
export const readsAsLines = (text: string) => !matches(text, LINE).includes(null)
export const readsAsGammas = (text: string) =>
  items(text).length > 0 && !matches(text, GAMMA).includes(null)
export const readsAsResonances = (text: string) => !matches(text, RESONANCE).includes(null)

/** The measurement as the input file that docs/input.md describes. */
export function toToml(m: Measurement): string {
  const table = (header: string, rows: [string, string | undefined][]) =>
    [header, ...rows.filter(([, value]) => value).map(([key, value]) => `${key} = ${value}`)]
      .filter((line) => line !== '')
      .join('\n')
  const c = m.calibration
  const seconds = m.duration && String(Number(m.duration) * UNITS[m.unit])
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
    table('[detector]', [['energy_points', `[${points.join(', ')}]`]]),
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
      ]),
    ),
    ...m.nuclides.map((nuclide) =>
      table(`[target.${nuclide.name}]`, [
        ['element', text(nuclide.element)],
        ['abundance', measured(nuclide.abundance, nuclide.abundanceSigma)],
        ['thermal', measured(nuclide.thermal, nuclide.thermalSigma)],
        ['integral', measured(nuclide.integral, nuclide.integralSigma)],
        ['effective_energy_ev', measured(nuclide.energy, nuclide.energySigma)],
        ['westcott', number(nuclide.westcott)],
        ['product', text(nuclide.product)],
        ['half_life_s', measured(nuclide.halfLife, nuclide.halfLifeSigma)],
        ['lines', gammas(nuclide.lines)],
        ['resonances', resonances(nuclide.resonances)],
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
const number = (value: string) => value && String(Number(value))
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

function lines(value: string): string | undefined {
  const line = ([, kev, first, last, factor, sigma]: RegExpExecArray) => {
    const more = [
      first && `region = [${first}, ${last}]`,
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

interface InputCounting {
  spectrum: string
  started: string
  live?: number
  real?: number
  lines?: (number | { kev: number; region?: [number, number]; correction?: Measured })[]
}

/** An input file as JSON, with its dates as text. */
export interface Input {
  name: string
  irradiation: { end: string; seconds: number }
  flux?: { alpha?: Measured; neutron_temperature_k?: number }
  detector: {
    energy_points: [energy: number, channel: number][]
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
  })[]
  target?: Record<
    string,
    {
      element: string
      abundance: Measured
      thermal: Measured
      integral: Measured
      effective_energy_ev: Measured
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
    points: input.detector.energy_points.map(([energy, channel]) => ({
      energy: shown(energy),
      channel: shown(channel),
    })),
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
      }
    }),
    nuclides: Object.entries(input.target ?? {}).map(([name, own]) => {
      const [abundance, abundanceSigma] = pair(own.abundance)
      const [thermal, thermalSigma] = pair(own.thermal)
      const [integral, integralSigma] = pair(own.integral)
      const [energy, energySigma] = pair(own.effective_energy_ev)
      const [halfLife, halfLifeSigma] = pair(own.half_life_s)
      return {
        name,
        element: own.element,
        abundance,
        abundanceSigma,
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

const written = (value: Measured) => pair(value).filter(Boolean).join(' ± ')

const fromCounting = (count: InputCounting): Counting => ({
  spectrum: count.spectrum,
  started: local(count.started),
  live: shown(count.live),
  real: shown(count.real),
  lines: (count.lines ?? [])
    .map((line) => {
      if (typeof line === 'number') return shown(line)
      const region = line.region ? ` in ${line.region.join('-')}` : ''
      const correction = line.correction === undefined ? '' : ` x ${written(line.correction)}`
      return `${line.kev}${region}${correction}`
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
