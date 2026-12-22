import { For, Show } from 'solid-js'
import type { Flux, Monitor, Share } from '../evaluation'
import { NeutronFigure } from '../figures/neutrons'
import { download } from '../files'
import { percent } from '../format'
import { BackToExample, Onward, Page, Provenance, Quantity } from '../page'
import { result } from '../session'

const LEAST_SHARE = 0.01
const MOST_SHARES = 5

export function FluxPage() {
  const evaluation = () => result().evaluation
  return (
    <Page title="Flux" lead={evaluation().name}>
      <Provenance />
      <div class="surface hero">
        <NeutronFigure flux={evaluation().flux} fast={typicalFast(evaluation().monitors)} />
      </div>
      <FluxFigures flux={evaluation().flux} />
      <FastFigures monitors={evaluation().monitors} />
      <Show when={!result().own}>
        <p class="note">
          The spectra were computed for a thermal flux of 5 × 10<sup>11</sup>, an epithermal flux of
          1 × 10<sup>10</sup>, an alpha of 0.08 and a fast flux of 2 × 10<sup>11</sup>.
        </p>
      </Show>

      <Show when={evaluation().warnings.length > 0}>
        <h2>Worth checking</h2>
        <ul class="list">
          <For each={evaluation().warnings}>{(warning) => <li>{warning}</li>}</For>
        </ul>
      </Show>

      <Show when={evaluation().alternatives.length > 0}>
        <h2>Another flux explains these monitors too</h2>
        <p>
          The equations have more than one solution. A monitor of another kind, or a known alpha,
          would tell them apart.
        </p>
        <For each={evaluation().alternatives}>{(flux) => <FluxFigures flux={flux} />}</For>
      </Show>

      <h2>What limits the uncertainty</h2>
      <p>Measure the longest bar better to narrow the result.</p>
      <div class="budgets">
        <Budget name="Thermal flux" shares={evaluation().flux.thermal_budget} />
        <Budget name="Epithermal flux" shares={evaluation().flux.epithermal_budget} />
      </div>

      <Show when={result().own}>
        <h2>Keep it</h2>
        <p>
          Open the setup here again with its spectra, or run it with the <code>fluxfoil</code>{' '}
          command.
        </p>
        <div class="actions">
          <button
            type="button"
            onClick={() => download('irradiation.toml', 'application/toml', result().input)}
          >
            Save the setup
          </button>
          <button
            type="button"
            onClick={() =>
              download('evaluation.json', 'application/json', JSON.stringify(evaluation(), null, 2))
            }
          >
            Save the results
          </button>
          <BackToExample />
        </div>
      </Show>
      <Onward href="/peaks" title="Peaks and rates">
        Next
      </Onward>
    </Page>
  )
}

function FluxFigures(props: { flux: Flux }) {
  return (
    <dl class="stats">
      <div>
        <dt>Thermal flux (cm⁻² s⁻¹)</dt>
        <dd>
          <Quantity of={props.flux.thermal} />
        </dd>
      </div>
      <div>
        <dt>Epithermal flux (cm⁻² s⁻¹)</dt>
        <dd>
          <Quantity of={props.flux.epithermal} />
        </dd>
      </div>
      <div class="minor">
        <dt>Thermal to epithermal ratio</dt>
        <dd>
          <Quantity of={props.flux.ratio} />
        </dd>
      </div>
      <div class="minor">
        <dt>Alpha, the slope of the epithermal flux</dt>
        <dd>
          <Quantity of={props.flux.alpha} />
        </dd>
      </div>
    </dl>
  )
}

/** The fast flux from the monitor that sees the widest part of it. */
function typicalFast(monitors: Monitor[]): number | undefined {
  const seen = monitors.flatMap(({ fast }) => fast ?? [])
  return seen.sort((a, b) => a.median_mev - b.median_mev)[0]?.flux.value
}

function FastFigures(props: { monitors: Monitor[] }) {
  const seen = () => props.monitors.filter((monitor) => monitor.fast)
  return (
    <Show when={seen().length > 0}>
      <h2>Fast flux</h2>
      <p>
        The flux of neutrons fresh from fission that would give each of these monitors its rate.
      </p>
      <dl class="stats">
        <For each={seen()}>
          {(monitor) => (
            <div>
              <dt>
                From {monitor.name}, {monitor.target} (cm⁻² s⁻¹)
              </dt>
              <dd>
                <Quantity of={monitor.fast!.flux} />
              </dd>
              <dd class="aside">
                Half of its reactions come from neutrons above{' '}
                {monitor.fast!.median_mev.toFixed(1)} MeV.
              </dd>
            </div>
          )}
        </For>
      </dl>
    </Show>
  )
}

function Budget(props: { name: string; shares: Share[] }) {
  const shown = () =>
    props.shares.filter((share) => share.fraction >= LEAST_SHARE).slice(0, MOST_SHARES)
  return (
    <section>
      <h3>{props.name}, share of its variance</h3>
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
