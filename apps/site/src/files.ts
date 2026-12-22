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

/** Separates the input file from the others, which are named by their path from
 * its folder, or from the chosen folder without one. */
export function arrange(chosen: File[]): { input?: File; others: Map<string, File> } {
  const paths = new Map(chosen.map((file) => [file.webkitRelativePath || file.name, file]))
  const input = inputPath([...paths.keys()])
  const top = chosen[0]?.webkitRelativePath.split('/')[0]
  const root = input === undefined ? `${top}/` : folder(input)
  const others = [...paths]
    .filter(([path]) => !path.endsWith('.toml'))
    .map(([path, file]) => [path.startsWith(root) ? path.slice(root.length) : path, file] as const)
  return { input: input === undefined ? undefined : paths.get(input), others: new Map(others) }
}

/** The name among `names` of the spectrum that an input file calls `wanted`. A
 * file chosen without its folder matches by its name alone; one from another
 * folder never does. */
export function match(names: string[], wanted: string): string | undefined {
  const path = wanted.replace(/^\.\//, '')
  return [path, path.slice(folder(path).length)].find((name) => names.includes(name))
}

/** Hands `text` to the person as a file. */
export function download(name: string, type: string, text: string) {
  const url = URL.createObjectURL(new Blob([text], { type }))
  const link = document.createElement('a')
  link.href = url
  link.download = name
  link.click()
  URL.revokeObjectURL(url)
}
