type Text = Pick<File, 'text'>

/** Files by their path from the folder of the input file. */
export type Files = ReadonlyMap<string, Text>

const folder = (path: string) => path.slice(0, path.lastIndexOf('/') + 1)
const depth = (path: string) => path.split('/').length

/** The input file among the chosen ones: the least nested, and
 * irradiation.toml before others beside it. */
function inputPath(paths: string[]): string | undefined {
  const usual = (path: string) => (path.endsWith('irradiation.toml') ? 0 : 1)
  return paths
    .filter((path) => path.endsWith('.toml'))
    .sort((a, b) => depth(a) - depth(b) || usual(a) - usual(b))[0]
}

export function arrange(chosen: Iterable<File>): { input?: File; files: Files } {
  const paths = new Map([...chosen].map((file) => [file.webkitRelativePath || file.name, file]))
  const input = inputPath([...paths.keys()])
  const root = folder(input ?? '')
  const files = new Map(
    [...paths].map(([path, file]) => [path.startsWith(root) ? path.slice(root.length) : path, file]),
  )
  return { input: input === undefined ? undefined : paths.get(input), files }
}

/** The file of a spectrum. A file chosen without its folder matches by its
 * name alone; one from another folder never does. */
export function find(files: Files, spectrum: string): Text | undefined {
  const path = spectrum.replace(/^\.\//, '')
  return files.get(path) ?? files.get(path.slice(folder(path).length))
}
