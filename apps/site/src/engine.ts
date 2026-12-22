import type { Evaluation } from './evaluation'
import type { Input } from './measurement'
import init, {
  evaluate as run,
  read_file,
  read_input,
  targets as listTargets,
} from './wasm/fluxfoil_wasm'

/** Settles when the functions below can be called. */
export const ready = init()

export interface Target {
  name: string
  element: string
  /** Reacts only with fast neutrons. */
  fast: boolean
}

/** What a file says about one count. A part it does not have is null. */
export interface CountFile {
  format: string
  started: string | null
  live: number | null
  real: number | null
  /** The first belongs to channel 1. */
  counts: number[] | null
  areas: { energy_kev: number; net: number; net_sigma: number }[] | null
  /** Where the file's own energy scale puts `LANDMARKS`. */
  channels: number[] | null
}

/** Strong lines of Eu-152 that span its spectrum, in keV. */
export const LANDMARKS = [121.78, 344.28, 1408.01]

export type Files = Record<string, Uint8Array<ArrayBuffer>>

const opened = new WeakMap<Uint8Array, CountFile>()

/** Throws when `bytes` is of no known format. */
export function readFile(bytes: Uint8Array): CountFile {
  const known = opened.get(bytes)
  if (known) return known
  const file: CountFile = JSON.parse(read_file(bytes, new Float64Array(LANDMARKS)))
  opened.set(bytes, file)
  return file
}

export const targets = (): Target[] => JSON.parse(listTargets())
export const readInput = (text: string): Input => JSON.parse(read_input(text))

export function evaluate(input: string, files: Files): Evaluation {
  return JSON.parse(run(input, Object.keys(files), Object.values(files)))
}
