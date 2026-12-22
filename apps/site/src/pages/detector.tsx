import { createMemo, createSignal, For, Show } from 'solid-js'
import { readSpectrum } from '../engine'
import { CountingOptions, Input, Measured, ProblemText, Select } from '../fields'
import { type Mark, SpectrumFigure } from '../figures/spectrum'
import type { Calibration } from '../measurement'
import { change, files, measurement } from '../session'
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
      <h2>Energy scale</h2>
      <EnergyScale />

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
        <Input
          id="calibration-started"
          label="Start of its count"
          hint="Count it in the same place in front of the detector as the monitors."
          kind="moment"
          value={calibration().started}
          onValue={(value) => set('started', value)}
        />
      </div>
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

function EnergyScale() {
  const points = () => measurement.points
  const [active, setActive] = createSignal(
    Math.max(
      0,
      measurement.points.findIndex((point) => !point.channel),
    ),
  )
  const spectrum = createMemo(() => {
    const text = files()[measurement.calibration.spectrum]
    return text === undefined ? undefined : readSpectrum(text)
  })
  const marks = (): Mark[] =>
    points()
      .filter((point) => Number(point.channel) > 0)
      .map((point) => ({ channel: Number(point.channel), label: point.energy }))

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
                Click the peak of <strong>{points()[active()]?.energy || 'the chosen energy'} keV</strong>
                , then the next one.
                <Show when={measurement.calibration.nuclide === 'Eu-152'}>
                  {' '}
                  In Eu-152, 121.78 keV is the tall peak on the left and 1408.01 keV the last tall one
                  on the right.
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
