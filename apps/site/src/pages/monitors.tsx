import { useNavigate } from '@solidjs/router'
import { createSignal, flush, For, onSettled, Show } from 'solid-js'
import { targetLabel } from '../elements'
import { CountingOptions, goTo, Input, Measured, ProblemText, Select } from '../fields'
import { type Monitor, newMonitor } from '../measurement'
import { STEPS } from '../nav'
import { OwnData } from '../own-data'
import { catalogue, change, measurement, names, problems, solve } from '../session'
import { StepPage } from '../step'

export function MonitorsPage() {
  const navigate = useNavigate()
  const [failure, setFailure] = createSignal<string>()
  const elsewhere = () =>
    STEPS.filter(([step]) => step !== 'monitors' && problems().some((p) => p.step === step))

  async function finish() {
    setFailure(undefined)
    if (elsewhere().length > 0) return
    try {
      await solve()
      navigate('/flux')
    } catch (error) {
      setFailure(error instanceof Error ? error.message : String(error))
    }
  }

  return (
    <StepPage
      step="monitors"
      title="Monitors"
      lead="What each foil or wire was made of, and when it was counted."
      action="Find the flux"
      onDone={finish}
    >
      <div class="monitors">
        <For each={measurement.monitors}>
          {(monitor, i) => <MonitorFields monitor={monitor} at={i()} />}
        </For>
      </div>
      <ProblemText field="add-monitor" />
      <button
        type="button"
        id="add-monitor"
        onClick={() => {
          change((m) => void m.monitors.push(newMonitor('', '', '')))
          flush()
          goTo(`monitor-${measurement.monitors.length - 1}-name`)
        }}
      >
        Add a monitor
      </button>
      <OwnData />

      <Show when={elsewhere().length > 0}>
        <p class="notice">
          Still to finish:{' '}
          <For each={elsewhere()}>
            {([step, title], i) => (
              <>
                {i() > 0 ? ', ' : ''}
                <a href={`/${step}`}>{title}</a>
              </>
            )}
          </For>
        </p>
      </Show>
      <div role="alert">
        <Show when={failure()}>{(text) => <p class="problem multiline">{text()}</p>}</Show>
      </div>
    </StepPage>
  )
}

const SHAPES: [string, string][] = [
  ['', 'Leave self-shielding out'],
  ['foil', 'Foil'],
  ['wire', 'Wire'],
  ['sphere', 'Sphere'],
  ['known', 'Give the shielding factors'],
]

function MonitorFields(props: { monitor: Monitor; at: number }) {
  let card!: HTMLDetailsElement
  const id = () => `monitor-${props.at}`
  const m = () => props.monitor
  const set = (key: keyof Monitor, value: string) =>
    change((all) => void (all.monitors[props.at][key] = value))
  const lacking = (at: number) => problems().some((p) => p.field.startsWith(`monitor-${at}-`))

  // Only the first monitor that lacks something starts open.
  onSettled(() => {
    const first = measurement.monitors.findIndex((_, at) => lacking(at))
    card.open = first === props.at
  })

  return (
    <details class="card" ref={card}>
      <summary>
        <strong>{m().name || 'New monitor'}</strong>
        <span>{m().target}</span>
        <span class="state">{lacking(props.at) ? 'To fill in' : `${m().mass} mg`}</span>
      </summary>
      <div class="fields">
        <Input id={`${id()}-name`} label="Name" value={m().name} onValue={(v) => set('name', v)} />
        <div class="pair">
          <Select
            id={`${id()}-target`}
            label="Element that captures"
            value={m().target}
            onValue={(v) => set('target', v)}
            options={[
              ['', 'Choose'],
              ...catalogue()!.map((target): [string, string] => [target.name, targetLabel(target)]),
            ]}
          />
          <Select
            id={`${id()}-spectrum`}
            label="Spectrum"
            value={m().spectrum}
            onValue={(v) => set('spectrum', v)}
            options={[['', 'Choose'], ...names().map((name): [string, string] => [name, name])]}
          />
        </div>
        <Input
          id={`${id()}-started`}
          label="Start of its count"
          kind="moment"
          value={m().started}
          onValue={(v) => set('started', v)}
        />
        <Measured
          id={`${id()}-mass`}
          label="Mass of the whole piece"
          unit="mg"
          value={m().mass}
          onValue={(v) => set('mass', v)}
          sigma={m().massSigma}
          onSigma={(v) => set('massSigma', v)}
        />
        <Input
          id={`${id()}-composition`}
          label="Alloy (optional)"
          hint="Mass fractions that add up to 1, as in Au 0.001, Al 0.999. Empty: the pure element."
          wide
          value={m().composition}
          onValue={(v) => set('composition', v)}
        />
        <div class="pair">
          <Select
            id={`${id()}-shape`}
            label="Shape"
            value={m().shape}
            onValue={(v) => set('shape', v)}
            options={SHAPES}
          />
          <Show when={m().shape === 'foil'}>
            <Input
              id={`${id()}-thickness`}
              label="Thickness"
              kind="number"
              unit="mm"
              value={m().thickness}
              onValue={(v) => set('thickness', v)}
            />
          </Show>
          <Show when={m().shape === 'wire' || m().shape === 'sphere' || (m().shape === 'foil' && !m().thickness)}>
            <Input
              id={`${id()}-diameter`}
              label={m().shape === 'foil' ? 'Or diameter, if round' : 'Diameter'}
              kind="number"
              unit="mm"
              value={m().diameter}
              onValue={(v) => set('diameter', v)}
            />
          </Show>
        </div>
        <Show when={m().shape === 'known'}>
          <Measured
            id={`${id()}-thermalFactor`}
            label="Thermal self-shielding factor"
            value={m().thermalFactor}
            onValue={(v) => set('thermalFactor', v)}
            sigma={m().thermalFactorSigma}
            onSigma={(v) => set('thermalFactorSigma', v)}
          />
          <Measured
            id={`${id()}-resonanceFactor`}
            label="Resonance self-shielding factor"
            value={m().resonanceFactor}
            onValue={(v) => set('resonanceFactor', v)}
            sigma={m().resonanceFactorSigma}
            onSigma={(v) => set('resonanceFactorSigma', v)}
          />
        </Show>
        <CountingOptions id={id()} of={m()} onValue={set}>
          <Input
            id={`${id()}-density`}
            label="Density"
            hint="Empty: estimated from the elements"
            kind="number"
            unit="g/cm³"
            value={m().density}
            onValue={(v) => set('density', v)}
          />
        </CountingOptions>
        <button
          type="button"
          class="quiet"
          onClick={() => {
            const { at } = props
            change((all) => void all.monitors.splice(at, 1))
          }}
        >
          Remove this monitor
        </button>
      </div>
    </details>
  )
}
