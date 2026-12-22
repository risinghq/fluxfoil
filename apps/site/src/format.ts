import type { Uncertain } from './evaluation'

export function signed(text: string): string {
  return text.replaceAll('-', '−')
}

/** A value with two figures of its uncertainty, and the power of ten that
 * multiplies it. */
export function figure({ value, sigma }: Uncertain): { text: string; power?: number } {
  const largest = Math.max(Math.abs(value), sigma)
  if (largest === 0) return { text: '0' }
  if (sigma === 0) return { text: signed(String(Number(value.toPrecision(4)))) }
  const exponent = Math.floor(Math.log10(largest))
  // Plain numbers from 0.01 to 9999 need no power of ten.
  const shown = exponent >= -2 && exponent < 4 ? 0 : exponent
  const unit = 10 ** shown
  const decimals = Math.max(0, 1 - Math.floor(Math.log10(sigma / unit)))
  const both = `${(value / unit).toFixed(decimals)} ± ${(sigma / unit).toFixed(decimals)}`
  return shown === 0 ? { text: signed(both) } : { text: signed(`(${both})`), power: shown }
}

const whole = new Intl.NumberFormat('en', { maximumFractionDigits: 0 })
const short = new Intl.NumberFormat('en', { notation: 'compact' })

export const counts = (n: number) => whole.format(n)
export const compact = (n: number) => short.format(n)
export const percent = (fraction: number, decimals = 0) =>
  signed(`${(100 * fraction).toFixed(decimals)} %`)
