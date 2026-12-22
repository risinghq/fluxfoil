import type { JSX } from '@solidjs/web'
import { For, Show } from 'solid-js'
import { targetLabel } from './elements'
import { counts } from './format'
import type { Counting } from './measurement'
import { catalogue, opened, shownProblem } from './session'

interface Named {
  /** Also the name that problems.ts gives the field. */
  id: string
  label: string
  hint?: JSX.Element
}

const describedBy = (id: string, hint: unknown) =>
  [hint && `${id}-hint`, shownProblem(id) && `${id}-problem`].filter(Boolean).join(' ') || undefined

function Field(props: Named & { children: JSX.Element }) {
  return (
    <div class="field">
      <label for={props.id}>{props.label}</label>
      <Show when={props.hint}>
        <p class="hint" id={`${props.id}-hint`}>
          {props.hint}
        </p>
      </Show>
      <ProblemText field={props.id} />
      <div class="controls">{props.children}</div>
    </div>
  )
}

export function ProblemText(props: { field: string }) {
  return (
    <Show when={shownProblem(props.field)}>
      {(message) => (
        <p class="problem" id={`${props.field}-problem`}>
          {message()}
        </p>
      )}
    </Show>
  )
}

export interface InputProps extends Named {
  value: string
  onValue: (value: string) => void
  kind?: 'number' | 'moment' | 'date' | 'text'
  unit?: string
  wide?: boolean
}

export function Input(props: InputProps & { children?: JSX.Element }) {
  return (
    <Field id={props.id} label={props.label} hint={props.hint}>
      <Box {...props} described={describedBy(props.id, props.hint)} />
      <Show when={props.unit}>
        <span class="unit">{props.unit}</span>
      </Show>
      {props.children}
    </Field>
  )
}

/** A number with its standard uncertainty. */
export function Measured(props: InputProps & { sigma: string; onSigma: (value: string) => void }) {
  return (
    <Field id={props.id} label={props.label} hint={props.hint}>
      <Box {...props} kind="number" described={describedBy(props.id, props.hint)} />
      <span aria-hidden="true">±</span>
      <Box
        id={`${props.id}-sigma`}
        name={`${props.label}, uncertainty`}
        kind="number"
        value={props.sigma}
        onValue={props.onSigma}
      />
      <Show when={props.unit}>
        <span class="unit">{props.unit}</span>
      </Show>
    </Field>
  )
}

function Box(
  props: Pick<InputProps, 'id' | 'value' | 'onValue' | 'kind' | 'wide'> & {
    name?: string
    described?: string
  },
) {
  const types = { number: 'text', moment: 'datetime-local', date: 'date', text: 'text' }
  return (
    <input
      id={props.id}
      class={{ number: props.kind === 'number', wide: props.wide === true }}
      type={types[props.kind ?? 'text']}
      step={props.kind === 'moment' ? 1 : undefined}
      inputmode={props.kind === 'number' ? 'decimal' : undefined}
      autocomplete="off"
      spellcheck={false}
      aria-label={props.name}
      aria-describedby={props.described}
      aria-invalid={shownProblem(props.id) ? 'true' : undefined}
      value={props.value}
      onInput={(event) => props.onValue(event.currentTarget.value.trimStart())}
    />
  )
}

export function Select(
  props: Named & {
    value: string
    onValue: (value: string) => void
    options?: [value: string, label: string][]
    children?: JSX.Element
  },
) {
  return (
    <Field id={props.id} label={props.label} hint={props.hint}>
      <select
        id={props.id}
        aria-describedby={describedBy(props.id, props.hint)}
        aria-invalid={shownProblem(props.id) ? 'true' : undefined}
        onChange={(event) => props.onValue(event.currentTarget.value)}
      >
        <Options options={props.options ?? []} value={props.value} />
        {props.children}
      </select>
    </Field>
  )
}

/** Every target, those of slow neutrons apart from those of fast ones. */
export function TargetOptions(props: { value: string }) {
  const options = (fast: boolean) =>
    catalogue()!
      .filter((target) => target.fast === fast)
      .map((target): [string, string] => [target.name, targetLabel(target)])
  return (
    <>
      <optgroup label="Slow neutrons">
        <Options options={options(false)} value={props.value} />
      </optgroup>
      <optgroup label="Fast neutrons">
        <Options options={options(true)} value={props.value} />
      </optgroup>
    </>
  )
}

export function Options(props: { options: [value: string, label: string][]; value: string }) {
  return (
    <For each={props.options}>
      {([value, label]) => (
        <option value={value} selected={value === props.value}>
          {label}
        </option>
      )}
    </For>
  )
}

/** The start of a count, which many files state. */
export function Started(props: {
  id: string
  hint?: string
  of: Counting
  onValue: (value: string) => void
}) {
  const stated = () => opened()[props.of.spectrum]?.started
  const hint = () =>
    [stated() && `Empty: ${stated()!.replace('T', ' ')}, as in the file.`, props.hint]
      .filter(Boolean)
      .join(' ')
  return (
    <Input
      id={`${props.id}-started`}
      label="Start of its count"
      hint={hint()}
      kind="moment"
      value={props.of.started}
      onValue={props.onValue}
    />
  )
}

/** The part of a count that its file and the catalogue usually settle. */
export function CountingOptions(props: {
  id: string
  of: Counting
  onValue: (key: keyof Counting, value: string) => void
  children?: JSX.Element
}) {
  const stated = (key: 'live' | 'real') => {
    const file = opened()[props.of.spectrum]
    if (!file) return undefined
    const time = file[key]
    return time === null ? 'The file does not say' : `Empty: ${counts(time)}, as in the file`
  }
  const untimed = () => {
    const file = opened()[props.of.spectrum]
    return !!file && (file.live === null || file.real === null)
  }
  return (
    <details class="more" open={untimed()}>
      <summary>Counting times and lines</summary>
      <div class="fields">
        <div class="pair">
          <Input
            id={`${props.id}-live`}
            label="Live time"
            hint={stated('live')}
            kind="number"
            unit="s"
            value={props.of.live}
            onValue={(value) => props.onValue('live', value)}
          />
          <Input
            id={`${props.id}-real`}
            label="Real time"
            hint={stated('real')}
            kind="number"
            unit="s"
            value={props.of.real}
            onValue={(value) => props.onValue('real', value)}
          />
        </div>
        <Input
          id={`${props.id}-lines`}
          label="Lines (keV)"
          hint="Empty: the strong ones. Write 411.8 in 817-830 to choose the channels to sum, 411.8 sides 4+8 to choose how many on each side give the background, and 411.8 x 1.02 ± 0.01 to correct the counts for something that nothing else here covers."
          wide
          value={props.of.lines}
          onValue={(value) => props.onValue('lines', value)}
        />
        {props.children}
      </div>
    </details>
  )
}

/** Opens what hides a field, and moves to it. */
export function goTo(field: string) {
  const element = document.getElementById(field)
  for (let at = element?.closest('details'); at; at = at.parentElement?.closest('details')) {
    at.open = true
  }
  element?.focus({ preventScroll: true })
  element?.scrollIntoView({ block: 'center' })
}
