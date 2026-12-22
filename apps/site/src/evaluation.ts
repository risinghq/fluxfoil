/** The JSON of the library's `Evaluation`, as far as the page shows it. */

export interface Uncertain {
  value: number
  sigma: number
}

export interface Share {
  source: string
  fraction: number
}

export interface Flux {
  thermal: Uncertain
  epithermal: Uncertain
  ratio: Uncertain
  alpha: Uncertain
  thermal_budget: Share[]
  epithermal_budget: Share[]
  /** Empty when the monitors only just determine the flux. */
  residuals: number[]
}

export interface Peak {
  region: [first: number, last: number]
  net: number
  net_sigma: number
  trace: { first: number; counts: number[]; continuum: number[] }
}

export interface Line {
  energy_kev: number
  peak: Peak
}

export interface Monitor {
  name: string
  target: string
  lines: Line[]
  rate: Uncertain
  thermal_shielding: Uncertain
  resonance_shielding: Uncertain
}

export interface FittedPoint extends Line {
  efficiency: number
  deviation: number
  deviation_sigma: number
}

export interface Efficiency {
  degree: number
  reduced_chi_squared: number | null
  curve: { energy_kev: number; efficiency: Uncertain }[]
  points: FittedPoint[]
}

export interface Evaluation {
  name: string
  flux: Flux
  alternatives: Flux[]
  monitors: Monitor[]
  efficiency: Efficiency
  warnings: string[]
}
