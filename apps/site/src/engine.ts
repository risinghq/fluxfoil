import type { Evaluation } from './evaluation'
import init, { evaluate as run, spectra } from './wasm/fluxfoil_wasm'

/** Settles when the functions below can be called. */
export const ready = init()

/** The spectra that an input file names. Throws when the text is not valid. */
export { spectra }

export function evaluate(input: string, texts: Map<string, string>): Evaluation {
  return JSON.parse(run(input, [...texts.keys()], [...texts.values()]))
}
