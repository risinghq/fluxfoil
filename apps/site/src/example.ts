import input from '../../../crates/fluxfoil/examples/synthetic/irradiation.toml?raw'
import type { Evaluation } from './evaluation'
import type { Files } from './files'
import evaluation from './wasm/example.json?raw'

const spectra = import.meta.glob<string>('../../../crates/fluxfoil/examples/synthetic/*.TKA', {
  query: '?raw',
  import: 'default',
})

const files: Files = new Map(
  Object.entries(spectra).map(([path, text]) => [path.slice(path.lastIndexOf('/') + 1), { text }]),
)

export const example = { input, files, evaluation: JSON.parse(evaluation) as Evaluation }
