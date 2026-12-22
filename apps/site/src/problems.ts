import type { CountFile } from './engine'
import {
  type Counting,
  type Measurement,
  readsAsComposition,
  readsAsCurve,
  readsAsGammas,
  readsAsLines,
  readsAsResonances,
  readsAsSides,
  usesCrystal,
} from './measurement'
import { commaProblem, parse } from './number'

export type Step = 'spectra' | 'irradiation' | 'detector' | 'monitors'

/** What is missing or wrong in a field. `field` is the id of its control. */
export interface Problem {
  step: Step
  field: string
  message: string
}

const NUCLIDE = /^[A-Z][a-z]?-\d+m?\d*$/
const REACTION = /^[A-Z][a-z]?-\d+m?\d*\(n,[^()\s]+\)$/
const SYMBOL = /^[A-Z][a-z]?$/

/** `files` holds what each file says, by name, and `fast` the targets that need
 * fast neutrons. */
export function problemsOf(
  m: Measurement,
  files: Record<string, CountFile>,
  fast: Set<string>,
): Problem[] {
  const found: Problem[] = []
  const report = (step: Step, field: string, message: string) =>
    found.push({ step, field, message })
  const above = (value: string) => parse(value) > 0 && Number.isFinite(parse(value))
  const atLeastZero = (value: string) => parse(value) >= 0
  /** Reports a refused `value`, and says so when its comma is the reason. */
  const refuse = (step: Step, field: string, value: string, message: string) =>
    report(step, field, commaProblem(value) ?? message)

  const optional = (step: Step, field: string, value: string) => {
    if (value !== '' && !above(value)) refuse(step, field, value, 'Enter a number above zero.')
  }
  const uncertainty = (step: Step, field: string, sigma: string) => {
    if (!atLeastZero(sigma)) refuse(step, field, sigma, 'Enter a number of zero or more.')
  }
  const measured = (step: Step, field: string, value: string, sigma: string, missing: string) => {
    if (!above(value)) refuse(step, field, value, missing)
    else uncertainty(step, field, sigma)
  }
  const fraction = (field: string, value: string, sigma: string) => {
    if (parse(value) > 1) report('monitors', field, 'Enter a fraction, 1 at most.')
    else measured('monitors', field, value, sigma, 'Enter a fraction above zero.')
  }
  const count = (step: Step, id: string, of: Counting) => {
    const file = files[of.spectrum]
    if (!of.started && !file?.started) report(step, `${id}-started`, 'Enter when the count began.')
    for (const time of ['live', 'real'] as const) {
      const missing = file && file[time] === null && !of[time]
      if (missing) report(step, `${id}-${time}`, `The file has no ${time} time. Enter it.`)
      optional(step, `${id}-${time}`, of[time])
    }
    if (!readsAsLines(of.lines)) {
      report(
        step,
        `${id}-lines`,
        'Write each line as 411.8, as 411.8 in 817-830 or as 411.8 x 1.02 ± 0.01, with a comma and a space between lines.',
      )
    }
  }

  const used = [m.calibration, ...m.monitors].map((of) => of.spectrum).filter(Boolean)
  const absent = [...new Set(used)].filter((name) => !(name in files))
  if (absent.length > 0) report('spectra', 'files', `Add the missing files: ${absent.join(', ')}.`)
  else if (Object.keys(files).length === 0) report('spectra', 'files', 'Choose your spectra.')
  else if (!m.calibration.spectrum) {
    report('spectra', 'files', 'Say which spectrum is of the calibration source.')
  } else if (m.monitors.length === 0) {
    report('spectra', 'files', 'Say which spectra are of monitors.')
  }

  if (!m.end) report('irradiation', 'end', 'Enter when the irradiation ended.')
  measured('irradiation', 'duration', m.duration, '', 'Enter how long it lasted.')
  optional('irradiation', 'temperature', m.temperature)
  if (!Number.isFinite(parse(m.alpha))) {
    refuse('irradiation', 'alpha', m.alpha, 'Enter a number.')
  } else if (m.alpha === '' && m.alphaSigma !== '') {
    report('irradiation', 'alpha', 'Enter alpha, or clear its uncertainty.')
  } else uncertainty('irradiation', 'alpha', m.alphaSigma)

  const placed = m.points.filter((point) => point.energy && point.channel)
  const misread = placed.flatMap((point) => [point.energy, point.channel]).find((v) => !above(v))
  if (misread !== undefined) {
    refuse('detector', 'channel-0', misread, 'Enter energies and channels above zero.')
  } else if (placed.length === 1 || (placed.length === 0 && scaleOf(m, files) === 'missing')) {
    report('detector', 'channel-0', 'Give the channels of two or more energies.')
  }
  if (!readsAsSides(m.continuum)) {
    report('detector', 'continuum', 'Write 4, or 4+8 for the left and the right.')
  }
  if (usesCrystal(m.crystal)) {
    for (const field of ['diameter', 'length', 'distance'] as const) {
      const missing = 'Enter all three, or none.'
      measured('detector', `crystal-${field}`, m.crystal[field], '', missing)
    }
    uncertainty('detector', 'crystal-deadLayer', m.crystal.deadLayer)
    uncertainty('detector', 'crystal-window', m.crystal.window)
  }
  const c = m.calibration
  measured('detector', 'activity', c.activity, c.activitySigma, 'Enter the certified activity.')
  if (!c.date) report('detector', 'date', 'Enter the date of the certificate.')
  count('detector', 'calibration', c)
  if (c.degree !== '' && !/^\d+$/.test(c.degree)) {
    report('detector', 'degree', 'Enter a whole number.')
  }

  m.monitors.forEach((monitor, i) => {
    const id = `monitor-${i}`
    const check = (field: string, message: string) => report('monitors', `${id}-${field}`, message)
    if (!monitor.name.trim()) check('name', 'Enter a name.')
    if (!monitor.target) check('target', 'Choose what it is made of.')
    if (!monitor.spectrum) check('spectrum', 'Choose its spectrum.')
    count('monitors', id, monitor)
    measured('monitors', `${id}-mass`, monitor.mass, monitor.massSigma, 'Enter its mass.')
    if (!readsAsComposition(monitor.composition)) {
      check('composition', 'Write each element with its mass fraction, as in Au 0.001, Al 0.999.')
    }
    optional('monitors', `${id}-density`, monitor.density)
    if (monitor.cover) {
      const missing = 'Enter the factor of the cover.'
      measured('monitors', `${id}-cadmium`, monitor.cadmium, monitor.cadmiumSigma, missing)
      if (parse(monitor.cadmium) > 1.2) check('cadmium', 'Enter a factor near 1, 1.2 at most.')
    }
    if (monitor.shape === 'foil' && !monitor.thickness && !monitor.diameter) {
      check('thickness', 'Enter its thickness, or its diameter if it is round.')
    } else if (monitor.shape === 'foil') optional('monitors', `${id}-thickness`, monitor.thickness)
    if ((monitor.shape === 'wire' || monitor.shape === 'sphere') && !monitor.diameter) {
      check('diameter', 'Enter its diameter.')
    } else if (monitor.shape) optional('monitors', `${id}-diameter`, monitor.diameter)
    if (monitor.shape === 'known') {
      fraction(`${id}-thermalFactor`, monitor.thermalFactor, monitor.thermalFactorSigma)
      fraction(`${id}-resonanceFactor`, monitor.resonanceFactor, monitor.resonanceFactorSigma)
    }
  })

  m.nuclides.forEach((nuclide, i) => {
    const id = `nuclide-${i}`
    const check = (field: string, message: string) => report('monitors', `${id}-${field}`, message)
    const quick = nuclide.kind === 'fast'
    if (!(quick ? REACTION : NUCLIDE).test(nuclide.name)) {
      check('name', quick ? 'Write it as in Zn-64(n,p).' : 'Write it as in In-115.')
    } else if (m.nuclides.findIndex((other) => other.name === nuclide.name) < i) {
      check('name', 'This one is already here.')
    }
    if (!SYMBOL.test(nuclide.element)) check('element', 'Write its symbol, as in In.')
    if (!nuclide.product.trim()) check('product', 'Enter what it becomes.')
    fraction(`${id}-abundance`, nuclide.abundance, nuclide.abundanceSigma)
    const own = quick ? (['average'] as const) : (['thermal', 'integral', 'energy'] as const)
    for (const field of [...own, 'halfLife'] as const) {
      const sigma = nuclide[`${field}Sigma`]
      measured('monitors', `${id}-${field}`, nuclide[field], sigma, 'Enter a number above zero.')
    }
    if (quick) {
      optional('monitors', `${id}-median`, nuclide.median)
      if (!readsAsCurve(nuclide.curve)) {
        check('curve', 'Write two points or more, from the lowest energy, as in 2 43, 3 191.')
      }
    } else {
      optional('monitors', `${id}-westcott`, nuclide.westcott)
      if (!readsAsResonances(nuclide.resonances)) {
        check(
          'resonances',
          'Write four numbers for each resonance, with commas between resonances.',
        )
      }
    }
    if (!readsAsGammas(nuclide.lines)) {
      check('lines', 'Write each line with its intensity, as in 1293.6 84.8 ± 1.2.')
    }
  })
  m.elements.forEach((element, i) => {
    const id = `element-${i}`
    if (!SYMBOL.test(element.symbol)) {
      report('monitors', `${id}-symbol`, 'Write its symbol, as in In.')
    } else if (m.elements.findIndex((other) => other.symbol === element.symbol) < i) {
      report('monitors', `${id}-symbol`, 'This element is already here.')
    }
    const missing = 'Enter a number above zero.'
    measured('monitors', `${id}-weight`, element.weight, element.weightSigma, missing)
    measured('monitors', `${id}-density`, element.density, '', missing)
    if (element.absorption === '' || !atLeastZero(element.absorption)) {
      const message = 'Enter a number of zero or more.'
      refuse('monitors', `${id}-absorption`, element.absorption, message)
    }
  })
  const enough = m.alpha === '' ? 3 : 2
  if (m.monitors.filter((monitor) => !fast.has(monitor.target)).length < enough) {
    report(
      'monitors',
      'add-monitor',
      m.alpha === ''
        ? 'Add monitors until three capture slow neutrons. With two, give alpha on the Irradiation page.'
        : 'Add monitors until two capture slow neutrons.',
    )
  }
  return found
}

export type Scale = 'missing' | 'in the files' | 'not needed'

/** Whether the files say which channel belongs to which energy. Peak areas need
 * no such scale. */
export function scaleOf(m: Measurement, files: Record<string, CountFile>): Scale {
  const used = [m.calibration, ...m.monitors].flatMap((of) => files[of.spectrum] ?? [])
  if (used.length === 0 || used.some((file) => file.counts && !file.channels)) return 'missing'
  return used.some((file) => file.counts) ? 'in the files' : 'not needed'
}
