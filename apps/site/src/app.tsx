import { createMemo, createSignal, flush, For, Show } from 'solid-js'
import { Brand } from './brand'
import { evaluate, ready, spectra } from './engine'
import type { Evaluation } from './evaluation'
import { example } from './example'
import { arrange, type Files, find } from './files'
import { Results } from './results'

interface Outcome {
  evaluation: Evaluation
  input: string
  files: Files
}

const SOURCE = 'https://github.com/risinghq/fluxfoil'

const message = (error: unknown) => (error instanceof Error ? error.message : String(error))

export function App() {
  let results!: HTMLElement
  let failure!: HTMLDivElement
  const [input, setInput] = createSignal(example.input)
  const [files, setFiles] = createSignal<Files>(example.files)
  const [loaded, setLoaded] = createSignal(false)
  const [busy, setBusy] = createSignal(false)
  const [error, setError] = createSignal<string>()
  const [outcome, setOutcome] = createSignal<Outcome | undefined>(example)

  ready.then(
    () => setLoaded(true),
    () => setError('The evaluation did not load. Check the connection and reload the page.'),
  )

  // Half-typed text does not parse, so the list stays as it last was.
  const named = createMemo<string[]>((before = []) => {
    if (input() === example.input) return [...example.files.keys()]
    if (!loaded() || input() === '') return []
    try {
      return [...new Set(spectra(input()))]
    } catch {
      return before
    }
  })
  const pristine = () => input() === example.input && files() === example.files
  const stale = () => outcome()?.input !== input() || outcome()?.files !== files()

  /** Runs one action at a time and shows why it failed. */
  async function attempt(action: () => Promise<void>) {
    if (busy()) return
    setBusy(true)
    setError(undefined)
    try {
      await ready
      await action()
    } catch (error) {
      setError(message(error))
      flush()
      failure.scrollIntoView({ block: 'nearest' })
    } finally {
      setBusy(false)
    }
  }

  async function run(input: string, files: Files) {
    const names = [...new Set(spectra(input))]
    const missing = names.filter((name) => !find(files, name))
    if (missing.length > 0) {
      throw new Error(`Add the missing spectra: ${missing.join(', ')}`)
    }
    const texts = await Promise.all(names.map((name) => find(files, name)!.text()))
    const evaluation = evaluate(input, new Map(names.map((name, i) => [name, texts[i]])))
    setOutcome({ evaluation, input, files })
    flush()
    // On a phone the results are above the input file.
    const { top, bottom } = results.getBoundingClientRect()
    if (top > innerHeight / 2 || bottom < innerHeight / 2) {
      results.focus({ preventScroll: true })
      results.scrollIntoView()
    }
  }

  async function open(chosen: Iterable<File>) {
    const arranged = arrange(chosen)
    if (!arranged.input) {
      if (named().length > 0 && !named().some((name) => find(arranged.files, name))) {
        throw new Error('The input file names none of these files. Choose their input file too.')
      }
      const all = new Map([...files(), ...arranged.files])
      setFiles(all)
      if (named().length > 0 && named().every((name) => find(all, name))) await run(input(), all)
      return
    }
    const text = await arranged.input.text()
    setInput(text)
    setFiles(arranged.files)
    setOutcome(undefined)
    await run(text, arranged.files)
  }

  function restore() {
    setInput(example.input)
    setFiles(example.files)
    setOutcome(example)
    setError(undefined)
  }

  function download({ evaluation }: Outcome) {
    const url = URL.createObjectURL(
      new Blob([JSON.stringify(evaluation, null, 2)], { type: 'application/json' }),
    )
    const link = document.createElement('a')
    link.href = url
    link.download = 'evaluation.json'
    link.click()
    URL.revokeObjectURL(url)
  }

  return (
    <>
      <header>
        <Brand product="fluxfoil" />
        <nav aria-label="Project">
          <a href={`${SOURCE}/blob/master/docs/theory.md`}>Method</a>
          <a href={SOURCE}>Source</a>
        </nav>
      </header>
      <main>
        <section class="intro">
          <h1>Neutron flux of an irradiation position from activated monitors</h1>
          <p class="note">
            Choose the folder with your input file and its spectra. They stay on this device.
          </p>
          <div class="actions">
            <Picker folder label="Choose folder" onPick={(chosen) => attempt(() => open(chosen))} />
            <Picker label="Choose files" onPick={(chosen) => attempt(() => open(chosen))} />
            <Show when={!pristine()}>
              <button type="button" disabled={busy()} onClick={restore}>
                Show the example
              </button>
            </Show>
          </div>
        </section>

        <form
          onSubmit={(event) => {
            event.preventDefault()
            attempt(() => run(input(), files()))
          }}
        >
          <div class="field">
            <label for="input">Input file</label>
            <a href={`${SOURCE}/blob/master/docs/input.md`}>Format</a>
          </div>
          <textarea
            id="input"
            value={input()}
            spellcheck={false}
            autocapitalize="off"
            autocomplete="off"
            wrap="off"
            aria-describedby="error"
            onInput={(event) => setInput(event.currentTarget.value)}
            onKeyDown={(event) => {
              if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
                event.preventDefault()
                event.currentTarget.form?.requestSubmit()
              }
            }}
          />

          <Show when={named().length > 0}>
            <h2>Spectra</h2>
            <ul class="spectra">
              <For each={named()}>
                {(name) => (
                  <li class={{ missing: !find(files(), name) }}>
                    <span>{name}</span>
                    <span>{find(files(), name) ? 'Found' : 'Missing'}</span>
                  </li>
                )}
              </For>
            </ul>
          </Show>

          <div id="error" role="alert" ref={failure}>
            <Show when={error()}>{(text) => <p class="error">{text()}</p>}</Show>
          </div>
          <button class="primary" disabled={busy() || !loaded() || input().trim() === ''}>
            {busy() ? 'Evaluating' : 'Evaluate'}
          </button>
        </form>

        <section class="results" ref={results} tabindex="-1" aria-labelledby="results">
          <Show
            when={outcome()}
            fallback={
              <>
                <h2 id="results">Flux</h2>
                <p class="note">
                  The thermal and epithermal flux appear here, with their uncertainty and the peaks
                  behind them.
                </p>
              </>
            }
          >
            {(outcome) => (
              <>
                <div class="title">
                  <h2 id="results">{outcome().evaluation.name}</h2>
                  <button type="button" onClick={() => download(outcome())}>
                    Download JSON
                  </button>
                </div>
                <Show
                  when={outcome().input === example.input && outcome().files === example.files}
                >
                  <p class="note">
                    An example, with spectra computed for a thermal flux of 5 × 10<sup>11</sup>, an
                    epithermal flux of 1 × 10<sup>10</sup> and an alpha of 0.08.
                  </p>
                </Show>
                <div role="status">
                  <Show when={stale()}>
                    <p class="stale">The input has changed since this result.</p>
                  </Show>
                </div>
                <Results evaluation={outcome().evaluation} />
              </>
            )}
          </Show>
        </section>
      </main>
    </>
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
