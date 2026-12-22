import input from '../../../crates/fluxfoil/examples/synthetic/irradiation.toml?raw'
import type { Files } from './engine'
import type { Evaluation } from './evaluation'
import evaluation from './wasm/example.json?raw'

const texts = import.meta.glob<string>('../../../crates/fluxfoil/examples/synthetic/*.TKA', {
  query: '?raw',
  import: 'default',
})

const baseName = (path: string) => path.slice(path.lastIndexOf('/') + 1)

export const example = {
  input,
  evaluation: JSON.parse(evaluation) as Evaluation,
  async spectra(): Promise<Files> {
    const files = Object.entries(texts).map(async ([path, text]) => [
      baseName(path),
      new TextEncoder().encode(await text()),
    ])
    return Object.fromEntries(await Promise.all(files))
  },
}
