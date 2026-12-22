import { Show } from 'solid-js'
import { Input, Measured, Select } from './fields'
import type { Nuclide } from './measurement'
import { change, problems } from './session'

export const lacking = (id: string) => problems().some((p) => p.field.startsWith(`${id}-`))

interface KindProps {
  nuclide: Nuclide
  id: string
  set: (key: keyof Nuclide, value: string) => void
}

export function NuclideFields(props: { nuclide: Nuclide; at: number }) {
  const id = () => `nuclide-${props.at}`
  const n = () => props.nuclide
  const fast = () => n().kind === 'fast'
  const set = (key: keyof Nuclide, value: string) =>
    change((all) => void Object.assign(all.nuclides[props.at], { [key]: value }))

  /** Monitors made of this nuclide follow its name. */
  function rename(name: string) {
    const { at } = props
    change((all) => {
      const before = all.nuclides[at].name
      all.nuclides[at].name = name
      if (before === '') return
      for (const monitor of all.monitors) if (monitor.target === before) monitor.target = name
    })
  }

  return (
    <details class="card">
      <summary>
        <strong>{n().name || 'New nuclide'}</strong>
        <span class="state">{lacking(id()) ? 'To fill in' : n().product}</span>
      </summary>
      <div class="fields">
        <Select
          id={`${id()}-kind`}
          label="Reacts with"
          value={n().kind}
          onValue={(v) => set('kind', v)}
          options={[
            ['slow', 'Slow neutrons, by capture'],
            ['fast', 'Fast neutrons, above a threshold'],
          ]}
        />
        <div class="pair">
          <Input
            id={`${id()}-name`}
            label={fast() ? 'Nuclide and reaction' : 'Nuclide that captures'}
            hint={fast() ? 'As in Zn-64(n,p)' : 'As in In-115'}
            value={n().name}
            onValue={rename}
          />
          <Input
            id={`${id()}-element`}
            label="Its element"
            hint={fast() ? 'As in Zn' : 'As in In'}
            value={n().element}
            onValue={(v) => set('element', v)}
          />
        </div>
        <Measured
          id={`${id()}-abundance`}
          label="Isotopic abundance"
          hint="A fraction of the element, 1 at most"
          value={n().abundance}
          onValue={(v) => set('abundance', v)}
          sigma={n().abundanceSigma}
          onSigma={(v) => set('abundanceSigma', v)}
        />
        <Show when={fast()} fallback={<CaptureFields nuclide={n()} id={id()} set={set} />}>
          <ThresholdFields nuclide={n()} id={id()} set={set} />
        </Show>
        <Input
          id={`${id()}-product`}
          label="Nuclide it becomes"
          hint={fast() ? 'As in Cu-64' : 'As in In-116m'}
          value={n().product}
          onValue={(v) => set('product', v)}
        />
        <Measured
          id={`${id()}-halfLife`}
          label="Half-life of the product"
          unit="s"
          value={n().halfLife}
          onValue={(v) => set('halfLife', v)}
          sigma={n().halfLifeSigma}
          onSigma={(v) => set('halfLifeSigma', v)}
        />
        <Input
          id={`${id()}-lines`}
          label="Gamma lines"
          hint="Energy in keV and photons per 100 decays, as in 1293.6 84.8 ± 1.2, 1097.3 58.5 ± 0.8"
          wide
          value={n().lines}
          onValue={(v) => set('lines', v)}
        />
        <Show when={!fast()}>
          <details class="more">
            <summary>Westcott factor and resonances</summary>
            <div class="fields">
              <Input
                id={`${id()}-westcott`}
                label="Westcott factor"
                hint="Empty: 1"
                kind="number"
                value={n().westcott}
                onValue={(v) => set('westcott', v)}
              />
              <Input
                id={`${id()}-resonances`}
                label="Resonances"
                hint="Needed for self-shielding from a shape. For each one: energy, spin factor, neutron width and capture width, in eV, as in 132 0.5625 5.2701 0.47"
                wide
                value={n().resonances}
                onValue={(v) => set('resonances', v)}
              />
            </div>
          </details>
        </Show>
        <button
          type="button"
          class="quiet"
          onClick={() => {
            const { at } = props
            change((all) => void all.nuclides.splice(at, 1))
          }}
        >
          Remove this nuclide
        </button>
      </div>
    </details>
  )
}

function CaptureFields(props: KindProps) {
  return (
    <>
      <Measured
        id={`${props.id}-thermal`}
        label="Capture cross section at 2200 m/s"
        unit="barn"
        value={props.nuclide.thermal}
        onValue={(v) => props.set('thermal', v)}
        sigma={props.nuclide.thermalSigma}
        onSigma={(v) => props.set('thermalSigma', v)}
      />
      <Measured
        id={`${props.id}-integral`}
        label="Resonance integral"
        hint="Above 0.55 eV, with its 1/v part"
        unit="barn"
        value={props.nuclide.integral}
        onValue={(v) => props.set('integral', v)}
        sigma={props.nuclide.integralSigma}
        onSigma={(v) => props.set('integralSigma', v)}
      />
      <Measured
        id={`${props.id}-energy`}
        label="Effective resonance energy"
        unit="eV"
        value={props.nuclide.energy}
        onValue={(v) => props.set('energy', v)}
        sigma={props.nuclide.energySigma}
        onSigma={(v) => props.set('energySigma', v)}
      />
    </>
  )
}

function ThresholdFields(props: KindProps) {
  return (
    <>
      <Measured
        id={`${props.id}-average`}
        label="Mean cross section in the U-235 fission spectrum"
        unit="mb"
        value={props.nuclide.average}
        onValue={(v) => props.set('average', v)}
        sigma={props.nuclide.averageSigma}
        onSigma={(v) => props.set('averageSigma', v)}
      />
      <Input
        id={`${props.id}-curve`}
        label="Cross section by energy"
        hint="Needed to take part in the fast spectrum. Energy in MeV and millibarn, as in 2 43, 3 191, 5 494. Straight lines join the points, and it is zero outside them."
        wide
        value={props.nuclide.curve}
        onValue={(v) => props.set('curve', v)}
      />
      <Show when={!props.nuclide.curve}>
        <Input
          id={`${props.id}-median`}
          label="Energy above which half of the reactions happen"
          hint="Shown with the result. It can stay empty."
          kind="number"
          unit="MeV"
          value={props.nuclide.median}
          onValue={(v) => props.set('median', v)}
        />
      </Show>
    </>
  )
}
