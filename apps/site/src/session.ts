/** What the pages share: the measurement being filled in, its spectra and the
 * result on show. All of it is kept in this browser. */

import { createEffect, createMemo, createRoot, createSignal, createStore, deep } from 'solid-js'
import { cadmiumFactor, guessTarget, looksCovered, looksLikeCalibration } from './elements'
import {
  type CountFile,
  evaluate,
  type Files,
  readFile,
  readInput,
  ready,
  type Target,
  targets,
} from './engine'
import type { Evaluation } from './evaluation'
import { example } from './example'
import { arrange, match } from './files'
import { blank, fromInput, type Measurement, type Monitor, newMonitor, toToml } from './measurement'
import { type Problem, problemsOf, scaleOf, type Step } from './problems'

export interface Result {
  evaluation: Evaluation
  /** The input file behind it. */
  input: string
  /** Whether it comes from the person's own measurement. */
  own: boolean
  /** A spectrum changed after the evaluation. */
  replaced?: boolean
}

const exampleResult: Result = { evaluation: example.evaluation, input: example.input, own: false }

/** Changes with the shape of what is stored, so an older one is left alone. */
const PREFIX = 'fluxfoil.4.'

function recall<T>(key: string, otherwise: T): T {
  try {
    const text = localStorage.getItem(PREFIX + key)
    return text === null ? otherwise : JSON.parse(text)
  } catch {
    return otherwise
  }
}

function remember(key: string, value: unknown) {
  try {
    localStorage.setItem(PREFIX + key, JSON.stringify(value))
  } catch {
    // Without room or permission, the measurement lasts until the page closes.
  }
}

/** Storage holds text, and a file can be binary. */
const packed = (files: Files) =>
  Object.fromEntries(
    Object.entries(files).map(([name, bytes]) => [
      name,
      btoa(Array.from(bytes, (byte) => String.fromCharCode(byte)).join('')),
    ]),
  )
const unpacked = (files: Record<string, string>): Files =>
  Object.fromEntries(
    Object.entries(files).map(([name, text]) => [
      name,
      Uint8Array.from(atob(text), (character) => character.charCodeAt(0)),
    ]),
  )

function start() {
  const [measurement, change] = createStore<Measurement>(recall('measurement', blank()))
  const [files, setFiles] = createSignal<Files>(unpacked(recall('files', {})))
  const [result, setResult] = createSignal<Result>(recall('result', exampleResult))
  const [listed, setListed] = createSignal<Target[]>()
  const [broken, setBroken] = createSignal(false)
  /** The steps whose problems are on show, since the person tried to leave them. */
  const [tried, setTried] = createSignal<Step[]>([])

  ready.then(
    () => setListed(targets()),
    () => setBroken(true),
  )
  createEffect(
    () => JSON.stringify(deep(measurement)),
    (text) => remember('measurement', JSON.parse(text)),
  )
  createEffect(files, (files) => remember('files', packed(files)))
  createEffect(result, (result) => remember('result', result))

  /** The targets of the library and the person's own. */
  const catalogue = createMemo(() => {
    const own = measurement.nuclides
      .filter(({ name }) => name !== '')
      .map(({ name, element, kind }): Target => ({ name, element, fast: kind === 'fast' }))
    const kept = listed()?.filter(({ name }) => !own.some((nuclide) => nuclide.name === name))
    return kept && [...kept, ...own]
  })
  const names = createMemo(() => Object.keys(files()).sort((a, b) => a.localeCompare(b)))
  /** What each file says. Empty until the library has loaded. */
  const opened = createMemo((): Record<string, CountFile> => {
    if (!listed()) return {}
    return Object.fromEntries(names().map((name) => [name, readFile(files()[name])]))
  })
  const fast = createMemo(
    () => new Set(catalogue()?.flatMap(({ name, fast }) => (fast ? [name] : []))),
  )
  const problems = createMemo(() => problemsOf(deep(measurement), opened(), fast()))
  const scale = createMemo(() => scaleOf(deep(measurement), opened()))
  const input = createMemo(() => toToml(deep(measurement)))

  return {
    measurement,
    change,
    files,
    setFiles,
    names,
    opened,
    fast,
    scale,
    result,
    setResult,
    catalogue,
    broken,
    problems,
    tried,
    setTried,
    input,
  }
}

const session = createRoot(start)
export const { measurement, change, names, opened, fast, scale, result } = session
export const { catalogue, broken, problems } = session
const { files } = session

export const stale = () =>
  result().own && (result().replaced === true || result().input !== session.input())
export const begun = () => names().length > 0
export const done = (step: Step) => begun() && !problems().some((problem) => problem.step === step)
export const shownProblem = (field: string) =>
  problems().find((p) => p.field === field && session.tried().includes(p.step))?.message

/** Shows the problems of `step` from now on, and returns them. */
export function check(step: Step): Problem[] {
  session.setTried((tried) => [...new Set([...tried, step])])
  return problems().filter((problem) => problem.step === step)
}

export const showExample = () => session.setResult(exampleResult)

function replace(next: Measurement, spectra: Files) {
  change((m) => {
    Object.assign(m, next)
  })
  session.setFiles(spectra)
  session.setTried([])
}

export function startOver() {
  replace(blank(), {})
  showExample()
}

export async function fillInExample() {
  await ready
  replace(fromInput(readInput(example.input)), await example.spectra())
}

function setup(name: string, text: string): Measurement {
  try {
    return fromInput(readInput(text))
  } catch (error) {
    throw new Error(`${name} could not be read.\n${error instanceof Error ? error.message : error}`)
  }
}

/** Takes the files a person chose. Returns why each one left out was refused. */
export async function add(chosen: File[]): Promise<string[]> {
  await ready
  const { input, others } = arrange(chosen)
  const next = input && setup(input.name, await input.text())

  const spectra: Files = {}
  const refused: string[] = []
  for (const [name, file] of others) {
    const bytes = new Uint8Array(await file.arrayBuffer())
    try {
      readFile(bytes)
      spectra[name] = bytes
    } catch (error) {
      refused.push(`${name}: ${error instanceof Error ? error.message : error}`)
    }
  }

  const before = next ? {} : files()
  const fresh = Object.keys(spectra).filter((name) => !(name in before))
  const all = { ...before, ...spectra }
  if (next) replace(next, all)
  else session.setFiles(all)
  const differs = (a: Uint8Array, b: Uint8Array) =>
    a.length !== b.length || a.some((byte, i) => byte !== b[i])
  if (Object.keys(spectra).some((name) => name in before && differs(before[name], spectra[name]))) {
    session.setResult((result) => (result.own ? { ...result, replaced: true } : result))
  }

  change((m) => {
    for (const of of [m.calibration, ...m.monitors]) {
      of.spectrum = match(Object.keys(all), of.spectrum) ?? of.spectrum
    }
    // An input file already says what each spectrum is.
    if (next) return
    const used = [m.calibration, ...m.monitors].map((of) => of.spectrum)
    for (const name of fresh.filter((name) => !used.includes(name))) {
      const target = guessTarget(name, targets())
      if (!m.calibration.spectrum && looksLikeCalibration(name)) m.calibration.spectrum = name
      else if (target) m.monitors.push(monitorOf(name, target.name))
    }
  })
  return refused
}

export const stem = (file: string) => file.slice(file.lastIndexOf('/') + 1).replace(/\.[^.]*$/, '')

function monitorOf(file: string, target: string): Monitor {
  const monitor = newMonitor(stem(file), target, file)
  if (looksCovered(file) && !fast().has(target)) cover(monitor)
  return monitor
}

/** Puts a monitor under cadmium, with the factor usual for its target. */
export function cover(monitor: Monitor) {
  monitor.cover = 'cadmium'
  monitor.cadmium = cadmiumFactor(monitor.target)
  monitor.cadmiumSigma = ''
}

/** Changes what a monitor is evaluated by. What the new target cannot use goes. */
export function retarget(monitor: Monitor, target: string) {
  monitor.target = target
  if (fast().has(target)) {
    monitor.cover = ''
    monitor.shape = ''
  } else if (monitor.cover) cover(monitor)
}

export const CALIBRATION = 'calibration'

/** What a spectrum measured: `CALIBRATION`, a target or nothing. */
export function role(file: string): string {
  if (measurement.calibration.spectrum === file) return CALIBRATION
  return measurement.monitors.find((monitor) => monitor.spectrum === file)?.target ?? ''
}

export function setRole(file: string, role: string) {
  change((m) => {
    const monitor = m.monitors.find((monitor) => monitor.spectrum === file)
    if (m.calibration.spectrum === file) m.calibration.spectrum = ''
    if (role === CALIBRATION) m.calibration.spectrum = file
    if (role === CALIBRATION || role === '') {
      m.monitors = m.monitors.filter((monitor) => monitor.spectrum !== file)
    } else if (monitor) retarget(monitor, role)
    else m.monitors.push(monitorOf(file, role))
  })
}

export function removeFile(file: string) {
  setRole(file, '')
  session.setFiles(({ [file]: _, ...rest }) => rest)
}

/** Evaluates the measurement and shows its result. Throws what the evaluation
 * found wrong. */
export async function solve() {
  await ready
  const input = session.input()
  session.setResult({ evaluation: evaluate(input, files()), input, own: true })
}
