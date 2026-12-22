import { For, Show } from 'solid-js'
import type { Evaluation, Flux, Share, Uncertain } from './evaluation'
import { EfficiencyFigure } from './figures/efficiency'
import { PeakFigure } from './figures/peak'
import { figure, percent, signed } from './format'

const LEAST_SHARE = 0.01
const MOST_SHARES = 5

export function Results(props: { evaluation: Evaluation }) {
  const evaluation = () => props.evaluation
  const residuals = () => evaluation().flux.residuals

  return (
    <>
      <FluxFigures flux={evaluation().flux} />
      <Show when={evaluation().warnings.length > 0}>
        <ul class="warnings">
          <For each={evaluation().warnings}>{(warning) => <li>{warning}</li>}</For>
        </ul>
      </Show>
      <Show when={evaluation().alternatives.length > 0}>
        <h3>Another flux explains these monitors too</h3>
        <p>
          The equations have more than one solution. A monitor of another kind, or a known alpha,
          would tell them apart.
        </p>
        <For each={evaluation().alternatives}>{(flux) => <FluxFigures flux={flux} />}</For>
      </Show>

      <h3>What limits the uncertainty</h3>
      <div class="budgets">
        <Budget name="thermal" shares={evaluation().flux.thermal_budget} />
        <Budget name="epithermal" shares={evaluation().flux.epithermal_budget} />
      </div>

      <h3>Monitors</h3>
      <div class="scroll" tabindex="0" role="region" aria-label="Monitors">
        <table>
          <thead>
            <tr>
              <th scope="col">Monitor</th>
              <th scope="col">Reactions per atom (s⁻¹)</th>
              <th scope="col">Thermal shielding</th>
              <th scope="col">Resonance shielding</th>
              <Show when={residuals().length > 0}>
                <th scope="col">From the fit (σ)</th>
              </Show>
            </tr>
          </thead>
          <tbody>
            <For each={evaluation().monitors}>
              {(monitor, i) => (
                <tr>
                  <th scope="row">
                    {monitor.name} <span>{monitor.target}</span>
                  </th>
                  <td>
                    <Figure of={monitor.rate} />
                  </td>
                  <td>{monitor.thermal_shielding.value.toFixed(4)}</td>
                  <td>{monitor.resonance_shielding.value.toFixed(4)}</td>
                  <Show when={residuals().length > 0}>
                    <td>{signed(residuals()[i()].toFixed(1))}</td>
                  </Show>
                </tr>
              )}
            </For>
          </tbody>
        </table>
      </div>

      <h3>Peaks of the monitors</h3>
      <p class="note">Counts in each channel. The filled part is the net area above the continuum.</p>
      <div class="peaks">
        <For each={evaluation().monitors}>
          {(monitor) => (
            <For each={monitor.lines}>
              {(line) => <PeakFigure name={monitor.name} energy={line.energy_kev} peak={line.peak} />}
            </For>
          )}
        </For>
      </div>

      <h3>Detector efficiency</h3>
      <EfficiencyFigure efficiency={evaluation().efficiency} />
      <details>
        <summary>Peaks of the calibration source</summary>
        <div class="peaks">
          <For each={evaluation().efficiency.points}>
            {(point) => <PeakFigure name="source" energy={point.energy_kev} peak={point.peak} />}
          </For>
        </div>
      </details>
    </>
  )
}

function FluxFigures(props: { flux: Flux }) {
  return (
    <dl class="stats">
      <div>
        <dt>Thermal flux (cm⁻² s⁻¹)</dt>
        <dd>
          <Figure of={props.flux.thermal} />
        </dd>
      </div>
      <div>
        <dt>Epithermal flux (cm⁻² s⁻¹)</dt>
        <dd>
          <Figure of={props.flux.epithermal} />
        </dd>
      </div>
      <div>
        <dt>Thermal to epithermal ratio</dt>
        <dd>
          <Figure of={props.flux.ratio} />
        </dd>
      </div>
      <div>
        <dt>Alpha</dt>
        <dd>
          <Figure of={props.flux.alpha} />
        </dd>
      </div>
    </dl>
  )
}

function Budget(props: { name: string; shares: Share[] }) {
  const shown = () =>
    props.shares.filter((share) => share.fraction >= LEAST_SHARE).slice(0, MOST_SHARES)
  return (
    <section>
      <h4>Share of the {props.name} flux's variance</h4>
      <ul>
        <For each={shown()}>
          {(share) => (
            <li>
              <span>{share.source}</span>
              <span>{percent(share.fraction)}</span>
              <div class="share" style={{ 'inline-size': `${100 * share.fraction}%` }} />
            </li>
          )}
        </For>
      </ul>
    </section>
  )
}

function Figure(props: { of: Uncertain }) {
  const parts = () => figure(props.of)
  return (
    <>
      {parts().text}
      <Show when={parts().power !== undefined}>
        {' × 10'}
        <sup>{signed(String(parts().power))}</sup>
      </Show>
    </>
  )
}
