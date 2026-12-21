// The publisher lists only assets present in this build. Older distributions
// have no manifest, so their loaders can still try the named assets directly.
let listing;
function lifetime() {
  return globalThis.AbortSignal?.timeout?.(8000);
}
export function optionalAssets() {
  return listing ??= fetch('/assets/optional.json?v=32', {cache:'no-store',signal:lifetime()})
    .then(r=>r.ok ? r.json() : null)
    .then(data => data && typeof data.spells === 'boolean' && Array.isArray(data.voices) ? data : null)
    .catch(()=>null);
}

export async function assetJSON(path) {
  const response = await fetch('/assets/' + path + '?v=32', {cache:'no-cache',signal:lifetime()});
  if (!response.ok) throw new Error('Asset unavailable');
  return response.json();
}
