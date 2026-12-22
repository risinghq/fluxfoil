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
})

const NUMBER = String.raw`\d*\.?\d+(?:[eE][+-]?\d+)?`
/** `Au 0.001`, or `Au 0.001 ± 0.00002`. */
const PART = new RegExp(String.raw`^([A-Z][a-z]?)\s+(${NUMBER})(?:\s*±\s*(${NUMBER}))?$`)
/** `411.8`, or `411.8 in 817-830`. */
const LINE = new RegExp(String.raw`^(${NUMBER})(?:\s+in\s+(\d+)\s*[-–]\s*(\d+))?$`)

const items = (text: string) =>
  text
    .split(',')
    .map((item) => item.trim())
    .filter((item) => item !== '')

const matches = (text: string, form: RegExp) => items(text).map((item) => form.exec(item))
export const readsAsComposition = (text: string) => !matches(text, PART).includes(null)
export const readsAsLines = (text: string) => !matches(text, LINE).includes(null)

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
        ['shape', monitor.shape && text(monitor.shape)],
        ['thickness_mm', monitor.shape === 'foil' ? number(monitor.thickness) : undefined],
        ['diameter_mm', monitor.shape ? number(monitor.diameter) : undefined],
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

function composition(value: string): string | undefined {
  const parts = matches(value, PART).filter((part) => part !== null)
  if (parts.length === 0) return undefined
  return `{ ${parts.map(([, element, share, sigma]) => `${element} = ${measured(share, sigma)}`).join(', ')} }`
}

function lines(value: string): string | undefined {
  const all = matches(value, LINE).filter((line) => line !== null)
  if (all.length === 0) return undefined
  const line = ([, kev, first, last]: RegExpExecArray) =>
    first ? `{ kev = ${number(kev)}, region = [${first}, ${last}] }` : number(kev)
  return `[${all.map(line).join(', ')}]`
}

type Measured = number | [value: number, sigma: number]

interface InputCounting {
  spectrum: string
  started: string
  live?: number
  real?: number
  lines?: (number | { kev: number; region: [number, number] })[]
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
  })[]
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
      return {
        ...fromCounting(monitor),
        name: monitor.name,
        target: monitor.target,
        mass,
        massSigma,
        composition: Object.entries(monitor.composition ?? {})
          .map(([element, share]) => `${element} ${pair(share).filter(Boolean).join(' ± ')}`)
          .join(', '),
        density: shown(monitor.density),
        shape: monitor.shape ?? '',
        thickness: shown(monitor.thickness_mm),
        diameter: shown(monitor.diameter_mm),
      }
    }),
  }
}

const shown = (value?: number) => (value === undefined ? '' : String(value))

const pair = (value?: Measured): [string, string] =>
  Array.isArray(value) ? [shown(value[0]), shown(value[1])] : [shown(value), '']

const fromCounting = (count: InputCounting): Counting => ({
  spectrum: count.spectrum,
  started: local(count.started),
  live: shown(count.live),
  real: shown(count.real),
  lines: (count.lines ?? [])
    .map((line) =>
      typeof line === 'number' ? shown(line) : `${line.kev} in ${line.region.join('-')}`,
    )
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
