import type { Target } from './engine'

const NAMES: Record<string, string> = {
  Al: 'Aluminium',
  Sc: 'Scandium',
  Mn: 'Manganese',
  Co: 'Cobalt',
  Cu: 'Copper',
  Zr: 'Zirconium',
  Mo: 'Molybdenum',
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

/** The target that a file name such as `Au-2.TKA` or `gold.TKA` hints at. */
export function guessTarget(file: string, targets: Target[]): Target | undefined {
  const hints = words(file)
  const named = targets.filter(({ element }) =>
    [element, elementName(element)].some((name) => hints.includes(name.toLowerCase())),
  )
  return named.find(({ name }) => hints.includes(name.split('-')[1])) ?? named[0]
}

export const looksLikeCalibration = (file: string) =>
  words(file).some((word) => word === 'eu' || word === 'europium')
