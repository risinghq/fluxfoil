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
  /** One per monitor, null when the fit says nothing about it. */
  residuals: (number | null)[]
}

export interface Peak {
  net: number
  net_sigma: number
  /** Null when a file gives the area. */
  summed: Summed | null
}

export interface Summed {
  region: [first: number, last: number]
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
  /** Null for a monitor of fast neutrons. */
  shielding: { thermal: Uncertain; resonance: Uncertain } | null
  /** Null without a cadmium cover. */
  cadmium: Uncertain | null
  /** Null for a monitor of slow neutrons. */
  fast: FastFlux | null
}

export interface FastFlux {
  flux: Uncertain
  /** Half of the reactions happen above this energy. */
  median_mev: number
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
