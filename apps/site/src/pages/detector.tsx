import { createSignal, For, Match, Show, Switch } from 'solid-js'
import { type CountFile, LANDMARKS } from '../engine'
import { CountingOptions, Input, Measured, ProblemText, Select, Started } from '../fields'
import { type Mark, SpectrumFigure } from '../figures/spectrum'
import { type Calibration, type Crystal, usesCrystal } from '../measurement'
import { parse } from '../number'
import { change, measurement, opened, scale } from '../session'
import { StepPage } from '../step'

export function DetectorPage() {
  const calibration = () => measurement.calibration
  const set = (key: keyof Calibration, value: string) =>
    change((m) => void (m.calibration[key] = value))
  return (
    <StepPage
      step="detector"
      title="Detector"
      lead="The calibration source tells which channel belongs to which energy, and how many photons the detector catches."
    >
      <Show when={scale() !== 'not needed'}>
        <h2>Energy scale</h2>
        <Switch>
          <Match when={scale() === 'missing'}>
            <EnergyScale />
          </Match>
          <Match when={scale() === 'in the files'}>
            <ScaleInFiles />
          </Match>
        </Switch>
        <details class="more">
          <summary>Background under the peaks</summary>
          <div class="fields">
            <Input
              id="continuum"
              label="Channels on each side of a peak"
              hint="Their counts give the background. Empty: 4. Write 4+8 for 4 on the left and 8 on the right."
              value={measurement.continuum}
              onValue={(value) => change((m) => void (m.continuum = value))}
            />
          </div>
        </details>
      </Show>

      <h2>Calibration source</h2>
      <div class="fields">
        <Select
          id="nuclide"
          label="Nuclide"
          value={calibration().nuclide}
          onValue={(value) => set('nuclide', value)}
          options={[...new Set(['Eu-152', calibration().nuclide])].map((name) => [name, name])}
        />
        <Measured
          id="activity"
          label="Certified activity"
          unit="Bq"
          value={calibration().activity}
          onValue={(value) => set('activity', value)}
          sigma={calibration().activitySigma}
          onSigma={(value) => set('activitySigma', value)}
        />
        <Input
          id="date"
          label="Date of the certificate"
          kind="date"
          value={calibration().date}
          onValue={(value) => set('date', value)}
        />
        <Started
          id="calibration"
          hint="Count it in the same place in front of the detector as the monitors."
          of={calibration()}
          onValue={(value) => set('started', value)}
        />
      </div>
      <CrystalFields />
      <CountingOptions id="calibration" of={calibration()} onValue={set}>
        <Input
          id="degree"
          label="Degree of the efficiency curve"
          hint="Empty: 3, or less when there are few lines"
          kind="number"
          value={calibration().degree}
          onValue={(value) => set('degree', value)}
        />
      </CountingOptions>
    </StepPage>
  )
}

/** What the correction for coincidence summing needs. */
function CrystalFields() {
  const crystal = () => measurement.crystal
  const set = (key: keyof Crystal, value: string) => change((m) => void (m.crystal[key] = value))
  return (
    <details class="more" open={usesCrystal(crystal())}>
      <summary>Coincidence summing</summary>
      <div class="fields">
        <p>
          Two photons of one decay can arrive together, and then neither counts in its peak. Close
          to the detector this costs several percent. To correct for it, give the size of the
          germanium crystal, which the data sheet of the detector states.
        </p>
        <div class="pair">
          <Input
            id="crystal-diameter"
            label="Crystal diameter"
            kind="number"
            unit="mm"
            value={crystal().diameter}
            onValue={(value) => set('diameter', value)}
          />
          <Input
            id="crystal-length"
            label="Crystal length"
            kind="number"
            unit="mm"
            value={crystal().length}
            onValue={(value) => set('length', value)}
          />
        </div>
        <Input
          id="crystal-distance"
          label="From the source to the crystal"
          hint="Add the gap between the end cap and the crystal, often about 5 mm, to the distance from the source to the end cap."
          kind="number"
          unit="mm"
          value={crystal().distance}
          onValue={(value) => set('distance', value)}
        />
        <div class="pair">
          <Input
            id="crystal-deadLayer"
            label="Dead layer in front"
            hint="Empty: 0.7. Near 0 for an n-type crystal."
            kind="number"
            unit="mm"
            value={crystal().deadLayer}
            onValue={(value) => set('deadLayer', value)}
          />
          <Input
            id="crystal-window"
            label="Aluminium window"
            hint="Empty: 1"
            kind="number"
            unit="mm"
            value={crystal().window}
            onValue={(value) => set('window', value)}
          />
        </div>
      </div>
    </details>
  )
}

/** The counts of the calibration source, when it has a spectrum. */
const spectrum = (): (CountFile & { counts: number[] }) | undefined => {
  const file = opened()[measurement.calibration.spectrum]
  return file?.counts ? { ...file, counts: file.counts } : undefined
}

/** Shows the scale that the files bring, to check it by eye. */
function ScaleInFiles() {
  const own = () => measurement.points.some((point) => point.channel)
  const marks = () =>
    (spectrum()?.channels ?? []).map((channel, i): Mark => ({
      channel,
      label: String(LANDMARKS[i]),
    }))
  return (
    <Show
      when={!own()}
      fallback={
        <>
          <p>
            These points replace the scale in your files. Clear the channels to use the files again.
          </p>
          <EnergyScale />
        </>
      }
    >
      <p>
        Your files bring their own.
        <Show when={measurement.calibration.nuclide === 'Eu-152' && spectrum()}>
          {' '}
          The marks should stand on three peaks of Eu-152.
        </Show>
      </p>
      <Show when={spectrum()}>
        {(file) => (
          <div class="surface">
            <SpectrumFigure
              label={`Counts against channel in ${measurement.calibration.spectrum}`}
              counts={file().counts}
              marks={marks()}
            />
          </div>
        )}
      </Show>
      <details class="more">
        <summary>Set the scale by hand</summary>
        <EnergyScale />
      </details>
    </Show>
  )
}

function EnergyScale() {
  const points = () => measurement.points
  const [active, setActive] = createSignal(
    Math.max(
      0,
      measurement.points.findIndex((point) => !point.channel),
    ),
  )
  const marks = (): Mark[] =>
    points()
      .filter((point) => parse(point.channel) > 0)
      .map((point) => ({ channel: parse(point.channel), label: point.energy }))

  function place(channel: number) {
    const at = Math.min(active(), points().length - 1)
    change((m) => void (m.points[at].channel = String(channel)))
    const next = measurement.points.findIndex((point, i) => i !== at && !point.channel)
    setActive(next < 0 ? at : next)
  }

  return (
    <>
      <Show
        when={spectrum()}
        fallback={
          <p>
            <a href="/spectra">Choose the spectrum of the calibration source</a> to click its peaks
            here, or type the channels.
          </p>
        }
      >
        {(spectrum) => (
          <>
            <Show
              when={points().some((point) => !point.channel)}
              fallback={<p>To move a mark, choose its row below and click the right peak.</p>}
            >
              <p>
                Click the peak of{' '}
                <strong>{points()[active()]?.energy || 'the chosen energy'} keV</strong>, then the
                next one.
                <Show when={measurement.calibration.nuclide === 'Eu-152'}>
                  {' '}
                  In Eu-152, 121.78 keV is the tall peak on the left and 1408.01 keV the last tall
                  one on the right.
                </Show>
              </p>
            </Show>
            <div class="surface">
              <SpectrumFigure
                label={`Counts against channel in ${measurement.calibration.spectrum}`}
                counts={spectrum().counts}
                marks={marks()}
                onPick={place}
              />
            </div>
          </>
        )}
      </Show>
      <ProblemText field="channel-0" />
      <table class="points">
        <thead>
          <tr>
            <th scope="col">Energy (keV)</th>
            <th scope="col">Channel</th>
            <th scope="col">
              <span class="hidden">Remove</span>
            </th>
          </tr>
        </thead>
        <tbody>
          <For each={points()}>
            {(point, i) => (
              <tr class={{ active: i() === active() }} onFocusIn={() => setActive(i())}>
                <td>
                  <input
                    aria-label={`Energy ${i() + 1}`}
                    inputmode="decimal"
                    autocomplete="off"
                    value={point.energy}
                    onInput={(event) => {
                      const { value } = event.currentTarget
                      change((m) => void (m.points[i()].energy = value.trim()))
                    }}
                  />
                </td>
                <td>
                  <input
                    id={`channel-${i()}`}
                    aria-label={`Channel ${i() + 1}`}
                    inputmode="decimal"
                    autocomplete="off"
                    value={point.channel}
                    onInput={(event) => {
                      const { value } = event.currentTarget
                      change((m) => void (m.points[i()].channel = value.trim()))
                    }}
                  />
                </td>
                <td>
                  <Show when={points().length > 2}>
                    <button
                      type="button"
                      class="quiet"
                      aria-label={`Remove energy ${i() + 1}`}
                      onClick={() => {
                        const at = i()
                        change((m) => void m.points.splice(at, 1))
                        setActive(0)
                      }}
                    >
                      Remove
                    </button>
                  </Show>
                </td>
              </tr>
            )}
          </For>
        </tbody>
      </table>
      <button
        type="button"
        onClick={() => {
          change((m) => void m.points.push({ energy: '', channel: '' }))
          setActive(measurement.points.length - 1)
        }}
      >
        Add an energy
      </button>
    </>
  )
}
