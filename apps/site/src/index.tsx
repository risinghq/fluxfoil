import '@fontsource-variable/inter/wght.css'
import '@fontsource/ibm-plex-mono/400.css'
import { render } from '@solidjs/web'
import { Errored } from 'solid-js'
import { App } from './app'
import './styles.css'

render(
  () => (
    <Errored fallback={<p class="broken">The page stopped working. Reload it to start again.</p>}>
      <App />
    </Errored>
  ),
  document.getElementById('root')!,
)
