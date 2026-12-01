# Frontend stack: MiniJinja + HTMX + Alpine

The PHP twin uses Livewire + Flux Pro (its ADR-0001) for live birthplace search, tabbed calculate/decode, tooltips and progressive disclosure without a JSON API. Laravel for Rust 0.1 has no Livewire equivalent; it ships MiniJinja views with `.fragment(..)` partial renders, and Inertia. We chose server-rendered MiniJinja pages with HTMX swapping fragments returned by ordinary handlers, and Alpine for purely client-side bits (tabs, tooltips). It is the closest match to Livewire's server-driven model: no JSON API, and every codice fiscale computation stays in Rust, which is the point of the showcase. Styling is Tailwind via its standalone CLI, with HTMX and Alpine vendored into `public/`, so the build has no Node toolchain.

## Considered Options

- **Inertia + Vue/React**: first-party in the framework, but a whole JS app to maintain for a handful of interactive widgets, and the demo logic would drift toward the client.
- **MiniJinja + vanilla JS over small JSON endpoints**: the option PHP ADR-0001 rejected for the same reason — a separate API surface.

## Consequences

Flux Pro's Tabs and Combobox have no equivalent and are hand-built with Alpine; the look follows the PHP showcase's tokens but is not pixel-identical.
