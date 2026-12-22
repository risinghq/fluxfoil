const texts = import.meta.glob<string>(
  '../../../crates/fluxfoil/examples/synthetic/*.{toml,TKA}',
  { query: '?raw', import: 'default' },
)

export function example(): Promise<File[]> {
  return Promise.all(
    Object.entries(texts).map(
      async ([path, text]) => new File([await text()], path.slice(path.lastIndexOf('/') + 1)),
    ),
  )
}
