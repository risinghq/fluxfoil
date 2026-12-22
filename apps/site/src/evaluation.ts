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
  /** The share of its counts that summing leaves in the peak. Null without a crystal. */
  coincidence: Uncertain | null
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
  /** Half of the reactions happen above this energy. Null when nobody gave it. */
  median_mev: number | null
}

/** The spectrum that the monitors of fast neutrons agree on. */
export interface FastSpectrum {
  /** Of the neutrons above `above_mev`. */
  flux: Uncertain
  above_mev: number
  budget: Share[]
  groups: Group[]
}

export interface Group {
  low_mev: number
  high_mev: number
  flux: Uncertain
  /** What a fission spectrum of the same size has here. */
  fission: number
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
  /** Null without a cross section by energy. */
  fast: FastSpectrum | null
  monitors: Monitor[]
  efficiency: Efficiency
  warnings: string[]
}
