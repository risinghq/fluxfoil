import { For, flush } from 'solid-js'
import { goTo, Input, Measured } from './fields'
import { type Element, newElement, newNuclide } from './measurement'
import { lacking, NuclideFields } from './own-nuclide'
import { change, measurement } from './session'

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
