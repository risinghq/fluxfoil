import { For, Show } from 'solid-js'
import { PeakFigure } from '../figures/peak'
import { signed } from '../format'
import { Onward, Page, Provenance, Quantity } from '../page'
import { result } from '../session'

export function PeaksPage() {
  const monitors = () => result().evaluation.monitors
  const residuals = () => result().evaluation.flux.residuals
  const fitted = () => residuals().some((residual) => residual !== null)
  return (
    <Page
      title="Peaks and rates"
      lead="The filled part of each peak is its net area above the continuum. It gives the rate at which the atoms of that monitor reacted."
    >
      <Provenance />
      <div class="surface">
        <div class="peaks">
          <For each={monitors()}>
            {(monitor) => (
              <For each={monitor.lines}>
                {(line) => <PeakFigure name={monitor.name} line={line} />}
              </For>
            )}
          </For>
        </div>
      </div>

      <Show when={monitors().some(({ lines }) => lines.some((line) => line.coincidence))}>
        <p class="note">
          Two photons of one decay that arrive together do not count in their peaks. Each rate is
          corrected for the share of the counts that this summing leaves.
        </p>
      </Show>

      <h2>Reaction rates</h2>
      <p>
        A shielding factor below 1 means the monitor's surface kept slow neutrons from its inside.
        It does not apply to a monitor of fast neutrons.
        <Show when={fitted()}>
          {' '}
          The last column is how far each monitor lies from the fitted flux, in standard
          uncertainties.
        </Show>
      </p>
      <div class="scroll" tabindex="0" role="region" aria-label="Reaction rates">
        <table>
          <thead>
            <tr>
              <th scope="col">Monitor</th>
              <th scope="col">Per atom (s⁻¹)</th>
              <th scope="col">Thermal shielding</th>
              <th scope="col">Resonance shielding</th>
              <Show when={fitted()}>
                <th scope="col">From the fit</th>
              </Show>
            </tr>
          </thead>
          <tbody>
            <For each={monitors()}>
              {(monitor, i) => (
                <tr>
                  <th scope="row">
                    {monitor.name}{' '}
                    <span>
                      {monitor.target}
                      {monitor.cadmium ? ' under cadmium' : ''}
                    </span>
                  </th>
                  <td>
                    <Quantity of={monitor.rate} />
                  </td>
                  <td>{monitor.shielding?.thermal.value.toFixed(4)}</td>
                  <td>{monitor.shielding?.resonance.value.toFixed(4)}</td>
                  <Show when={fitted()}>
                    <td>{signed(residuals()[i()]?.toFixed(1) ?? '')}</td>
                  </Show>
                </tr>
              )}
            </For>
          </tbody>
        </table>
      </div>
      <Onward href="/efficiency" title="Detector efficiency">
        Next
      </Onward>
    </Page>
  )
}
