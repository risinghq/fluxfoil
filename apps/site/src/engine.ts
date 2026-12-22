import type { Evaluation } from './evaluation'
import type { Input } from './measurement'
import init, {
  evaluate as run,
  read_input,
  read_spectrum,
  targets as listTargets,
} from './wasm/fluxfoil_wasm'

/** Settles when the functions below can be called. */
export const ready = init()

export interface Target {
  name: string
  element: string
  lines_kev: number[]
}

export interface Spectrum {
  live: number
  real: number
  /** The first belongs to channel 1. */
  counts: number[]
}

export const targets = (): Target[] => JSON.parse(listTargets())
export const readInput = (text: string): Input => JSON.parse(read_input(text))
export const readSpectrum = (text: string): Spectrum => JSON.parse(read_spectrum(text))

export function evaluate(input: string, spectra: Record<string, string>): Evaluation {
  return JSON.parse(run(input, Object.keys(spectra), Object.values(spectra)))
}
