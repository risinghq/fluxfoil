/** Numbers as people type them, with a decimal point or a decimal comma. */

/** One number inside a longer text. */
export const NUMBER = String.raw`(?:\d+(?:[.,]\d+)?|[.,]\d+)(?:[eE][+-]?\d+)?`

/** `12,345` is twelve thousand to some and twelve to others. */
export const ambiguous = (text: string) => /^[+-]?[1-9]\d{0,2},\d{3}$/.test(text)

/** NaN when `text` is not a number, or could be two. An empty one is 0. */
export function parse(text: string): number {
  if (ambiguous(text)) return Number.NaN
  const decimal = Math.max(text.lastIndexOf('.'), text.lastIndexOf(','))
  const whole = text.slice(0, Math.max(decimal, 0))
  const rest = text.slice(Math.max(decimal, 0)).replace(',', '.')
  if (!/[.,]/.test(whole)) return Number(whole + rest)
  // The other mark, as in 1.234,5, can only group thousands.
  const mark = text[decimal] === ',' ? '.' : ','
  const groups = whole.split(mark)
  const grouped =
    /^[+-]?\d{1,3}$/.test(groups[0]) && groups.slice(1).every((g) => /^\d{3}$/.test(g))
  return grouped ? Number(groups.join('') + rest) : Number.NaN
}

/** Why `text` was refused, when a comma is the reason. */
export function commaProblem(text: string): string | undefined {
  if (!ambiguous(text)) return undefined
  return `Write ${text.replace(',', '')} or ${text.replace(',', '.')}. ${text} could be either.`
}
