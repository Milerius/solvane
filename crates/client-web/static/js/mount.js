import { sections } from './templates.js?v=32';

// Mount only static, authored markup before the first HUD or WASM binding.
for (const [id, markup] of Object.entries(sections)) {
  document.getElementById('slot-' + id).outerHTML = markup;
}
