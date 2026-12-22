import { createSignal, For, Show } from 'solid-js'
import type { CountFile } from '../engine'
import { Options, ProblemText, TargetOptions } from '../fields'
import { counts } from '../format'
import {
  add,
  begun,
  CALIBRATION,
  fillInExample,
  names,
  opened,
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
      return `Left out:\n${refused.join('\n')}`
    })

  return (
    <StepPage
      step="spectra"
      title="Spectra"
      lead="Choose the spectrum of your calibration source and those of your monitors, or tables of their peak areas. They stay on this device."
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

      <PasteTable onAdd={pick} />

      <Show
        when={begun()}
        fallback={
          <p class="note">
            Genie spectra (CNF, TKA) and reports, SPE files, text tables and Excel workbooks all
            work. If you saved a setup before, choose its <code>irradiation.toml</code> together
            with the files. No spectra at hand?{' '}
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

/** Takes peak areas copied from a spreadsheet or another program. */
function PasteTable(props: { onAdd: (files: File[]) => void }) {
  const [name, setName] = createSignal('')
  const [table, setTable] = createSignal('')
  return (
    <details class="more">
      <summary>Paste a table of peak areas</summary>
      <div class="fields">
        <div class="field">
          <label for="table-name">What it measured</label>
          <p class="hint" id="table-name-hint">
            As in gold, or Eu-152 for the calibration source
          </p>
          <div class="controls">
            <input
              id="table-name"
              autocomplete="off"
              aria-describedby="table-name-hint"
              value={name()}
              onInput={(event) => setName(event.currentTarget.value)}
            />
          </div>
        </div>
        <div class="field">
          <label for="table">Table</label>
          <p class="hint" id="table-hint">
            One row for each peak: its energy in keV, its net area and the standard uncertainty of
            that area. Copied cells of a spreadsheet work.
          </p>
          <div class="controls">
            <textarea
              id="table"
              rows="6"
              spellcheck={false}
              aria-describedby="table-hint"
              value={table()}
              onInput={(event) => setTable(event.currentTarget.value)}
            />
          </div>
        </div>
        <button
          type="button"
          disabled={!name().trim() || !table().trim()}
          onClick={() => {
            props.onAdd([new File([table()], `${name().trim()}.txt`)])
            setName('')
            setTable('')
          }}
        >
          Add the table
        </button>
      </div>
    </details>
  )
}

/** The format of a file and how much it holds. */
function summary(file: CountFile): string {
  const size = file.counts
    ? `${counts(file.counts.length)} channels`
    : `${counts(file.areas!.length)} peak ${file.areas!.length === 1 ? 'area' : 'areas'}`
  const time = file.live === null ? 'no counting time' : `${counts(file.live)} s live`
  return [file.format, size, time].join(', ')
}

function Row(props: { name: string }) {
  return (
    <li>
      <div>
        <strong>{props.name}</strong>
        <Show when={opened()[props.name]}>{(file) => <span>{summary(file())}</span>}</Show>
      </div>
      <select
        aria-label={`What ${props.name} measured`}
        onChange={(event) => setRole(props.name, event.currentTarget.value)}
      >
        <Options
          options={[
            ['', 'Not used'],
            [CALIBRATION, 'Calibration source'],
          ]}
          value={role(props.name)}
        />
        <TargetOptions value={role(props.name)} />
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
