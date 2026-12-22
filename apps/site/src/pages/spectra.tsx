import { createMemo, createSignal, For, Show } from 'solid-js'
import { targetLabel } from '../elements'
import { readSpectrum } from '../engine'
import { Options, ProblemText } from '../fields'
import { counts } from '../format'
import {
  add,
  begun,
  CALIBRATION,
  catalogue,
  files,
  fillInExample,
  names,
  removeFile,
  role,
  setRole,
  startOver,
} from '../session'
import { StepPage } from '../step'

export function SpectraPage() {
  const [note, setNote] = createSignal<string>()
  const [busy, setBusy] = createSignal(false)

  /** Runs one action at a time and shows why it failed. */
  async function attempt(action: () => Promise<string | undefined>) {
    if (busy()) return
    setBusy(true)
    setNote(undefined)
    try {
      setNote(await action())
    } catch (error) {
      setNote(error instanceof Error ? error.message : String(error))
    } finally {
      setBusy(false)
    }
  }

  const pick = (chosen: File[]) =>
    attempt(async () => {
      const refused = await add(chosen)
      if (refused.length === 0) return undefined
      return `Left out, since they are not TKA spectra: ${refused.join(', ')}`
    })

  return (
    <StepPage
      step="spectra"
      title="Spectra"
      lead="Choose the spectrum of your calibration source and those of your monitors. They stay on this device."
    >
      <div class="actions">
        <Picker label={begun() ? 'Add files' : 'Choose files'} onPick={pick} />
        <Picker folder label={begun() ? 'Add a folder' : 'Choose a folder'} onPick={pick} />
        <Show when={begun()}>
          <button
            type="button"
            class="quiet"
            onClick={() => {
              if (confirm('Clear the spectra and every value you entered?')) startOver()
            }}
          >
            Start over
          </button>
        </Show>
      </div>
      <div role="alert">
        <Show when={note()}>{(text) => <p class="notice multiline">{text()}</p>}</Show>
      </div>
      <div id="files" tabindex="-1">
        <ProblemText field="files" />
      </div>

      <Show
        when={begun()}
        fallback={
          <p class="note">
            A TKA file has one number per line. If you saved a setup before, choose its{' '}
            <code>irradiation.toml</code> together with the spectra. No spectra at hand?{' '}
            <button
              type="button"
              class="link"
              onClick={() => attempt(() => fillInExample().then(() => undefined))}
            >
              Fill in the example
            </button>
          </p>
        }
      >
        <h2>What each one measured</h2>
        <ul class="rows">
          <For each={names()}>{(name) => <Row name={name} />}</For>
        </ul>
      </Show>
    </StepPage>
  )
}

function Row(props: { name: string }) {
  const spectrum = createMemo(() => readSpectrum(files()[props.name]))
  const options = (): [string, string][] => [
    ['', 'Not used'],
    [CALIBRATION, 'Calibration source'],
    ...catalogue()!.map((target): [string, string] => [target.name, targetLabel(target)]),
  ]
  return (
    <li>
      <div>
        <strong>{props.name}</strong>
        <span>
          {counts(spectrum().live)} s live, {counts(spectrum().counts.length)} channels
        </span>
      </div>
      <select
        aria-label={`What ${props.name} measured`}
        onChange={(event) => setRole(props.name, event.currentTarget.value)}
      >
        <Options options={options()} value={role(props.name)} />
      </select>
      <button
        type="button"
        class="quiet"
        aria-label={`Remove ${props.name}`}
        onClick={() => removeFile(props.name)}
      >
        Remove
      </button>
    </li>
  )
}

function Picker(props: { label: string; folder?: boolean; onPick: (files: File[]) => void }) {
  let picker!: HTMLInputElement
  return (
    <>
      <button type="button" onClick={() => picker.click()}>
        {props.label}
      </button>
      <input
        ref={picker}
        type="file"
        multiple
        hidden
        webkitdirectory={props.folder}
        aria-label={props.label}
        onChange={(event) => {
          const chosen = [...(event.currentTarget.files ?? [])]
          // Cleared, so choosing the same files again counts as a change.
          event.currentTarget.value = ''
          if (chosen.length > 0) props.onPick(chosen)
        }}
      />
    </>
  )
}
