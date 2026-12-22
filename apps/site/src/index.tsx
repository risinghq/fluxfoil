import '@fontsource-variable/inter/wght.css'
import './styles/base.css'
import './styles/layout.css'
import './styles/parts.css'
import './styles/forms.css'
import './styles/figures.css'
import { render } from '@solidjs/web'
import { Errored } from 'solid-js'
import { Bar, Sidebar } from './nav'
import { Router } from './router'

render(
  () => (
    <Router>
      {(props) => (
        <div class="app">
          <a class="skip" href="#content">
            Skip to content
          </a>
          <Bar />
          <Sidebar />
          <main id="content" tabindex="-1">
            <Errored fallback={<p>The page stopped working. Reload it to start again.</p>}>
              {props.children}
            </Errored>
          </main>
        </div>
      )}
    </Router>
  ),
  document.getElementById('root')!,
)
