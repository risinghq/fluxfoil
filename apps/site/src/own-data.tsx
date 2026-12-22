import { For, flush } from 'solid-js'
import { goTo, Input, Measured } from './fields'
import { type Element, newElement, newNuclide, type Nuclide } from './measurement'
import { change, measurement, problems } from './session'

const lacking = (id: string) => problems().some((p) => p.field.startsWith(`${id}-`))

/** Nuclear data for monitors that the catalogue does not cover. */
export function OwnData() {
  const { nuclides, elements } = measurement
  return (
    <details class="more" open={nuclides.length + elements.length > 0}>
      <summary>Nuclides and elements that are not listed</summary>
      <div class="fields">
        <p>
          Give the data of a nuclide here, and it joins the list of each monitor. An element needs
          its own entry when neither the catalogue nor this list has it. An entry with the name of a
          listed one replaces it.
        </p>
        <div class="monitors">
          <For each={measurement.nuclides}>
            {(nuclide, i) => <NuclideFields nuclide={nuclide} at={i()} />}
          </For>
          <For each={measurement.elements}>
            {(element, i) => <ElementFields element={element} at={i()} />}
          </For>
        </div>
        <div class="pair">
          <button
            type="button"
            onClick={() => {
              change((m) => void m.nuclides.push(newNuclide()))
              flush()
              goTo(`nuclide-${measurement.nuclides.length - 1}-name`)
            }}
          >
            Add a nuclide
          </button>
          <button
            type="button"
            onClick={() => {
              change((m) => void m.elements.push(newElement()))
              flush()
              goTo(`element-${measurement.elements.length - 1}-symbol`)
            }}
          >
            Add an element
          </button>
        </div>
      </div>
    </details>
  )
}

function NuclideFields(props: { nuclide: Nuclide; at: number }) {
  const id = () => `nuclide-${props.at}`
  const n = () => props.nuclide
  const set = (key: keyof Nuclide, value: string) =>
    change((all) => void (all.nuclides[props.at][key] = value))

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
        <div class="pair">
          <Input
            id={`${id()}-name`}
            label="Nuclide that captures"
            hint="As in In-115"
            value={n().name}
            onValue={rename}
          />
          <Input
            id={`${id()}-element`}
            label="Its element"
            hint="As in In"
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
        <Measured
          id={`${id()}-thermal`}
          label="Capture cross section at 2200 m/s"
          unit="barn"
          value={n().thermal}
          onValue={(v) => set('thermal', v)}
          sigma={n().thermalSigma}
          onSigma={(v) => set('thermalSigma', v)}
        />
        <Measured
          id={`${id()}-integral`}
          label="Resonance integral"
          hint="Above 0.55 eV, with its 1/v part"
          unit="barn"
          value={n().integral}
          onValue={(v) => set('integral', v)}
          sigma={n().integralSigma}
          onSigma={(v) => set('integralSigma', v)}
        />
        <Measured
          id={`${id()}-energy`}
          label="Effective resonance energy"
          unit="eV"
          value={n().energy}
          onValue={(v) => set('energy', v)}
          sigma={n().energySigma}
          onSigma={(v) => set('energySigma', v)}
        />
        <Input
          id={`${id()}-product`}
          label="Nuclide it becomes"
          hint="As in In-116m"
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
              hint="Needed for self-shielding from a shape. For each one: energy, spin factor, neutron width and capture width, in eV, as in 340.8 0.4167 23.68 0.4097"
              wide
              value={n().resonances}
              onValue={(v) => set('resonances', v)}
            />
          </div>
        </details>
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

function ElementFields(props: { element: Element; at: number }) {
  const id = () => `element-${props.at}`
  const e = () => props.element
  const set = (key: keyof Element, value: string) =>
    change((all) => void (all.elements[props.at][key] = value))
  return (
    <details class="card">
      <summary>
        <strong>{e().symbol || 'New element'}</strong>
        <span class="state">{lacking(id()) ? 'To fill in' : 'Element'}</span>
      </summary>
      <div class="fields">
        <Input
          id={`${id()}-symbol`}
          label="Symbol"
          hint="As in In"
          value={e().symbol}
          onValue={(v) => set('symbol', v)}
        />
        <Measured
          id={`${id()}-weight`}
          label="Atomic weight"
          value={e().weight}
          onValue={(v) => set('weight', v)}
          sigma={e().weightSigma}
          onSigma={(v) => set('weightSigma', v)}
        />
        <div class="pair">
          <Input
            id={`${id()}-density`}
            label="Density"
            kind="number"
            unit="g/cm³"
            value={e().density}
            onValue={(v) => set('density', v)}
          />
          <Input
            id={`${id()}-absorption`}
            label="Absorption at 2200 m/s"
            kind="number"
            unit="barn"
            value={e().absorption}
            onValue={(v) => set('absorption', v)}
          />
        </div>
        <button
          type="button"
          class="quiet"
          onClick={() => {
            const { at } = props
            change((all) => void all.elements.splice(at, 1))
          }}
        >
          Remove this element
        </button>
      </div>
    </details>
  )
}
