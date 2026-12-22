import { Page } from '../page'

export function MissingPage() {
  return (
    <Page title="Page not found" lead="There is no page at this address.">
      <p class="actions">
        <a class="button" href="/">
          Go to the introduction
        </a>
      </p>
    </Page>
  )
}
