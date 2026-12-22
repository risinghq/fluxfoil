export function Brand(props: { product: string }) {
  return (
    <p class="brand">
      <a href="https://rising.sh">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path
            fill="currentColor"
            fill-rule="evenodd"
            d="M12 22A7 7 0 0 1 5 15A8 8 0 0 1 8 8A6 6 0 0 0 10 1A15 15 0 0 1 19 15A7 7 0 0 1 12 22ZM9 16a3 3 0 1 0 6 0a3 3 0 1 0-6 0Z"
          />
        </svg>
        rising.sh
      </a>
      <span>/ {props.product}</span>
    </p>
  )
}
