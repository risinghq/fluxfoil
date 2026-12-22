import { Input, Measured, Options } from '../fields'
import { type Unit, UNITS } from '../measurement'
import { change, measurement } from '../session'
import { StepPage } from '../step'

export function IrradiationPage() {
  return (
    <StepPage
      step="irradiation"
      title="Irradiation"
      lead="When the monitors were in the neutron flux. The flux is taken as constant all that time."
    >
      <div class="fields">
        <Input
          id="name"
          label="Name (optional)"
          hint="The title of the results"
          wide
          value={measurement.name}
          onValue={(value) => change((m) => void (m.name = value))}
        />
        <Input
          id="end"
          label="End of the irradiation"
          hint="Use the same clock for every date you enter."
          kind="moment"
          value={measurement.end}
          onValue={(value) => change((m) => void (m.end = value))}
        />
        <Input
          id="duration"
          label="Duration"
          kind="number"
          value={measurement.duration}
          onValue={(value) => change((m) => void (m.duration = value))}
        >
          <select
            aria-label="Unit of the duration"
            onChange={(event) => {
              const unit = event.currentTarget.value as Unit
              change((m) => void (m.unit = unit))
            }}
          >
            <Options
              options={Object.keys(UNITS).map((unit) => [unit, unit])}
              value={measurement.unit}
            />
          </select>
        </Input>
      </div>
      <details class="more">
        <summary>What you know of the neutron spectrum</summary>
        <div class="fields">
          <Measured
            id="alpha"
            label="Alpha"
            hint="Empty: found from three or more monitors"
            value={measurement.alpha}
            onValue={(value) => change((m) => void (m.alpha = value))}
            sigma={measurement.alphaSigma}
            onSigma={(value) => change((m) => void (m.alphaSigma = value))}
          />
          <Input
            id="temperature"
            label="Neutron temperature"
            hint="Empty: room temperature, 293.59 K"
            kind="number"
            unit="K"
            value={measurement.temperature}
            onValue={(value) => change((m) => void (m.temperature = value))}
          />
        </div>
      </details>
    </StepPage>
  )
}
