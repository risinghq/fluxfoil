import { For } from 'solid-js'
import { EfficiencyFigure } from '../figures/efficiency'
import { PeakFigure } from '../figures/peak'
import { Onward, Page, Provenance } from '../page'
import { result } from '../session'

export function EfficiencyPage() {
  const efficiency = () => result().evaluation.efficiency
  return (
    <Page
      title="Detector efficiency"
      lead="How many of the photons a source gives off end up in a peak. The calibration source gives the points, and the curve reads the efficiency for each monitor between them."
    >
      <Provenance />
      <div class="surface">
        <EfficiencyFigure efficiency={efficiency()} />
      </div>

      <h2>Peaks of the calibration source</h2>
      <p>A point far from the curve often has a peak that overlaps another.</p>
      <details class="more">
        <summary>Show the {efficiency().points.length} peaks</summary>
        <div class="peaks">
          <For each={efficiency().points}>
            {(point) => <PeakFigure name="Source" energy={point.energy_kev} peak={point.peak} />}
          </For>
        </div>
      </details>
      <Onward
        href="/spectra"
        title={result().own ? 'Change your measurement' : 'Evaluate your spectra'}
      >
        Next
      </Onward>
    </Page>
  )
}
