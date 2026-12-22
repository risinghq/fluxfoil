import { example } from '../example'
import { NeutronFigure } from '../figures/neutrons'
import { PeakFigure } from '../figures/peak'
import { Page } from '../page'

const { flux, monitors } = example.evaluation
const [gold] = monitors
const [line] = gold.lines

export function HomePage() {
  return (
    <Page
      title="Neutron flux from activated foils"
      lead="Leave a few small foils or wires where you want to know the flux. Their gamma spectra tell how many neutrons passed, and how fast they were."
    >
      <p class="actions">
        <a class="button primary" href="/spectra">
          Evaluate your spectra
        </a>
        <a class="button" href="/flux">
          See an example
        </a>
      </p>

      <ol class="cards">
        <li>
          <div class="surface">
            <FoilPicture />
          </div>
          <h2>Irradiate</h2>
          <p>Neutrons turn a few atoms of each foil radioactive.</p>
        </li>
        <li>
          <div class="surface">
            <PeakFigure name={gold.name} line={line} />
          </div>
          <h2>Count</h2>
          <p>The peak in its gamma spectrum says how many.</p>
        </li>
        <li>
          <div class="surface">
            <NeutronFigure flux={flux} height={136} plain />
          </div>
          <h2>Solve</h2>
          <p>Foils of different elements separate slow neutrons from fast ones.</p>
        </li>
      </ol>

      <h2>What you need</h2>
      <ul class="list">
        <li>
          The spectra of three or more foils, from Genie or as SPE files, or a table of their peak
          areas.
        </li>
        <li>The same for a Eu-152 source counted in the same place, and its certificate.</li>
        <li>When the irradiation and each count took place.</li>
        <li>The mass, material and size of each foil.</li>
      </ul>

      <h2>What you get</h2>
      <ul class="list">
        <li>The thermal and the epithermal flux, each with its uncertainty.</li>
        <li>
          The fast flux and its spectrum, from foils such as nickel that only fast neutrons
          activate.
        </li>
        <li>What that uncertainty comes from, so you know what to measure better.</li>
        <li>Every peak and the detector efficiency, to check by eye.</li>
      </ul>
      <p class="note">
        Your files stay on this device. The method and its sources are{' '}
        <a href="https://github.com/risinghq/fluxfoil/blob/master/docs/theory.md">written down</a>.
      </p>
    </Page>
  )
}

/** Neutrons on their way to a foil. */
function FoilPicture() {
  return (
    <svg class="picture" viewBox="0 0 200 136" aria-hidden="true">
      <path class="path" d="M20 34H86M8 68H86M28 102H86" />
      <path class="path faint" d="M112 34H184M112 102H172" />
      <circle cx="58" cy="34" r="4" />
      <circle cx="36" cy="68" r="4" />
      <circle cx="70" cy="102" r="4" />
      <rect x="92" y="16" width="14" height="104" rx="3" />
      <path class="ray" d="M110 66q6-9 12 0t12 0t12 0t12 0t12 0" />
    </svg>
  )
}
