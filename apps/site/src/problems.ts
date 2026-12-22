import { type Counting, type Measurement, readsAsComposition, readsAsLines } from './measurement'

export type Step = 'spectra' | 'irradiation' | 'detector' | 'monitors'

/** What is missing or wrong in a field. `field` is the id of its control. */
export interface Problem {
  step: Step
  field: string
  message: string
}

export function problemsOf(m: Measurement, files: string[]): Problem[] {
  const found: Problem[] = []
  const report = (step: Step, field: string, message: string) => found.push({ step, field, message })
  const above = (value: string) => Number(value) > 0 && Number.isFinite(Number(value))
  const atLeastZero = (value: string) => value === '' || Number(value) >= 0

  const optional = (step: Step, field: string, value: string) => {
    if (value !== '' && !above(value)) report(step, field, 'Enter a number above zero.')
  }
  const measured = (step: Step, field: string, value: string, sigma: string, missing: string) => {
    if (!above(value)) report(step, field, missing)
    else if (!atLeastZero(sigma)) report(step, field, 'Enter an uncertainty of zero or more.')
  }
  const count = (step: Step, id: string, of: Counting) => {
    if (!of.started) report(step, `${id}-started`, 'Enter when the count began.')
    optional(step, `${id}-live`, of.live)
    optional(step, `${id}-real`, of.real)
    if (!readsAsLines(of.lines)) {
      report(step, `${id}-lines`, 'Write each line as 411.8, or as 411.8 in 817-830.')
    }
  }

  const used = [m.calibration, ...m.monitors].map((of) => of.spectrum).filter(Boolean)
  const absent = [...new Set(used)].filter((name) => !files.includes(name))
  if (absent.length > 0) report('spectra', 'files', `Add the missing files: ${absent.join(', ')}.`)
  else if (files.length === 0) report('spectra', 'files', 'Choose your spectra.')
  else if (!m.calibration.spectrum) {
    report('spectra', 'files', 'Say which spectrum is of the calibration source.')
  } else if (m.monitors.length === 0) {
    report('spectra', 'files', 'Say which spectra are of monitors.')
  }

  if (!m.end) report('irradiation', 'end', 'Enter when the irradiation ended.')
  if (!above(m.duration)) report('irradiation', 'duration', 'Enter how long it lasted.')
  optional('irradiation', 'temperature', m.temperature)
  if (m.alpha !== '' && !Number.isFinite(Number(m.alpha))) {
    report('irradiation', 'alpha', 'Enter a number.')
  } else if (m.alpha === '' && m.alphaSigma !== '') {
    report('irradiation', 'alpha', 'Enter alpha, or clear its uncertainty.')
  } else if (!atLeastZero(m.alphaSigma)) {
    report('irradiation', 'alpha', 'Enter an uncertainty of zero or more.')
  }

  const placed = m.points.filter((point) => above(point.energy) && above(point.channel))
  if (placed.length < 2) {
    report('detector', 'channel-0', 'Give the channels of two or more energies.')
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
    if (monitor.shape === 'foil' && !monitor.thickness && !monitor.diameter) {
      check('thickness', 'Enter its thickness, or its diameter if it is round.')
    } else if (monitor.shape === 'foil') optional('monitors', `${id}-thickness`, monitor.thickness)
    if ((monitor.shape === 'wire' || monitor.shape === 'sphere') && !monitor.diameter) {
      check('diameter', 'Enter its diameter.')
    } else if (monitor.shape) optional('monitors', `${id}-diameter`, monitor.diameter)
  })
  const enough = m.alpha === '' ? 3 : 2
  if (m.monitors.length < enough) {
    report(
      'monitors',
      'add-monitor',
      m.alpha === ''
        ? 'Add monitors until there are three. With two, give alpha on the Irradiation page.'
        : 'Add monitors until there are two.',
    )
  }
  return found
}
