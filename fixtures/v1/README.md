# Version-1 canonical fixtures

- `evaluation-request.json` is the canonical valid mixed collection. It exercises both formula paths, a score tie, ID-only presentation ordering, metadata variants, and declared ownership references.
- `evaluation-result.json` is the evaluator's exact golden success for that request, including real JCS SHA-256 values.
- `evaluation-record.json` wraps that success once with fixed host provenance; it never duplicates the request.
- `invalid-dangling-request.json` and `validation-failure.json` are the canonical all-or-nothing relationship failure pair.

The files are pretty-printed for review. "Canonical" means their parsed JSON values are the version-1 golden examples; integrity fields hash RFC 8785 JSON Canonicalization Scheme bytes of the specified subvalues, not the pretty-printed file bytes.
