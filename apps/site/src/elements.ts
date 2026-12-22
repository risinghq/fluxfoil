import type { Target } from './engine'

const NAMES: Record<string, string> = {
  Al: 'Aluminium',
  Sc: 'Scandium',
  Ti: 'Titanium',
  Mn: 'Manganese',
  Fe: 'Iron',
  Co: 'Cobalt',
  Ni: 'Nickel',
  Cu: 'Copper',
  Zr: 'Zirconium',
  Nb: 'Niobium',
  Mo: 'Molybdenum',
  In: 'Indium',
  Au: 'Gold',
}

export const elementName = (symbol: string) => NAMES[symbol] ?? symbol
export const targetLabel = (target: Target) => `${elementName(target.element)}, ${target.name}`

const words = (file: string): string[] =>
  file
    .slice(file.lastIndexOf('/') + 1)
    .replace(/\.[^.]*$/, '')
    .toLowerCase()
    .match(/[a-z]+|\d+/g) ?? []

/** The target that a file name such as `Au-2.TKA` or `gold.TKA` hints at. One
 * that captures slow neutrons comes before one that needs fast ones. */
export function guessTarget(file: string, targets: Target[]): Target | undefined {
  const hints = words(file)
  const named = targets
    .filter(({ element }) =>
      [element, elementName(element)].some((name) => hints.includes(name.toLowerCase())),
    )
    .sort((a, b) => Number(a.fast) - Number(b.fast))
  return named.find(({ name }) => hints.includes(/\d+/.exec(name)?.[0] ?? '')) ?? named[0]
}

export const looksLikeCalibration = (file: string) =>
  words(file).some((word) => word === 'eu' || word === 'europium')

export const looksCovered = (file: string) =>
  words(file).some((word) => word === 'cd' || word === 'cadmium')

/** The share of a target's epithermal captures that 1 mm of cadmium lets
 * through. docs/theory.md, "Cadmium covers", has the sources. */
export const cadmiumFactor = (target: string) => (target === 'Au-197' ? '0.991' : '1')
