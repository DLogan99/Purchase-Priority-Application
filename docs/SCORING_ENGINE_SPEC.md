# Purchase Priority Application: Initial Scoring Model and Engine Contract

Last updated: 2026-08-31

Status: Normative for the initial engine prototype.

This specification resolves the provisional variable definitions, scoring formula, ranking behavior, collection-relative result, validation boundary, and reproducibility contract required before implementation. `docs/VARIABLES.md` remains the variable catalog; this document defines how the initial engine consumes and evaluates those variables.

The key words **must**, **must not**, **required**, and **may** are normative.

## 1. Initial-prototype scope

The initial engine evaluates a complete supplied collection with five active variables:

1. candidate age;
2. urgency;
3. perceived value;
4. price comparison; and
5. effect on other declared owned items.

The method score is collection-independent: another candidate cannot change it. It is not time-invariant, because a supplied later `evaluation_date` can move an item across an age threshold. Global rank and collection-relative score are collection-dependent.

The initial engine does not implement justification adjustments, external product research, questionnaires, filtered scopes, accounts, roles, or a user interface. Captured metadata is preserved in the evaluation snapshot but has no scoring effect.

## 2. Confirmed initial variable definitions

### 2.1 Candidate age

- `date_added` and the run-level `evaluation_date` are strict ISO calendar dates in `YYYY-MM-DD` form.
- `age_days` is the whole-calendar-day difference `evaluation_date - date_added` in the proleptic Gregorian calendar. Times and time zones are not involved.
- A `date_added` later than `evaluation_date` is invalid.
- The host or storage layer must preserve `date_added` for the life of a candidate ID. A stateless evaluator can validate the date but cannot enforce historical immutability by itself.
- The initial tiers use inclusive lower boundaries at 7, 30, and 240 days:

| Age in days | Tier ID | Catalog encoding | Factor points |
|---:|---|---:|---:|
| 0–6 | `new` | 1 | 0 |
| 7–29 | `week` | 2 | 1 |
| 30–239 | `month` | 4 | 3 |
| 240+ | `eight_months` | 5 | 4 |

The fixed day counts are the initial interpretation of one week, one month, and eight months. Calendar-month arithmetic is deferred.

### 2.2 Urgency

The required labels and initial meanings are:

| Label | Initial meaning | Catalog encoding | Ordinary factor points |
|---|---|---:|---:|
| `convenience` | Optional comfort, ease, or capability | 1 | 0 |
| `request` | An ordinary wanted or requested purchase | 3 | 2 |
| `priority` | A concrete near-term need that should precede ordinary wants | 5 | 4 |
| `urgent` | Delay has an immediate concrete adverse consequence, but the situation is not a true emergency | Special | Special |

`urgent` selects a protected scoring band. It is not encoded as an ordinary fourth point value. Every urgent item must score above every non-urgent item under every valid rule set.

Age is excluded from the urgent calculation rather than maximized. This prevents recent entry from lowering an urgent item while avoiding a fictitious age bonus. Perceived value, price comparison, and owned-item effect order urgent items when their resulting scores differ.

### 2.3 Perceived value

The initial engine accepts the user's direct required response:

| Response | Catalog encoding | Factor points |
|---|---:|---:|
| `low` | 1 | 0 |
| `medium` | 3 | 2 |
| `high` | 5 | 4 |

The later questionnaire and whether it should use psychological, physiological, behavioral-economic, or combined principles are deferred. They do not block the direct-input prototype.

### 2.4 Price comparison

The user supplies a required integer rating from 1 through 5. Higher always means a more favorable purchase price relative to the declared online comparison set.

| Rating | Initial anchor | Factor points |
|---:|---|---:|
| 1 | Much worse or more expensive | 0 |
| 2 | Somewhat worse or more expensive | 1 |
| 3 | Roughly typical | 2 |
| 4 | Somewhat better or less expensive | 3 |
| 5 | Much better or less expensive | 4 |

The required `basis` records which comparison the user made:

- `exact_product`: the same model and condition;
- `close_substitute`: the closest functionally equivalent alternative; or
- `category_typical`: the typical price in the relevant product category.

The exact product is preferred when credible comparisons exist, then a close substitute, then the category. The basis is diagnostic metadata and does not change the rating's points in version 1. If the user cannot make a credible comparison, the active input is missing and validation fails; the engine must not silently substitute a neutral rating.

### 2.5 Effect on declared owned items

The initial engine uses one required aggregate response:

| Response | Initial anchor | Catalog encoding | Factor points |
|---|---|---:|---:|
| `low` | No meaningful or only negligible benefit | 1 | 0 |
| `medium` | Materially improves or unlocks at least one declared owned item | 3 | 2 |
| `high` | Preserves or restores important use, or creates a substantial combined benefit | 5 | 4 |

Each request declares its owned-item inventory. The candidate input contains zero or more references into that inventory.

- `medium` and `high` require at least one valid owned-item reference.
- `low` may contain no references or valid references with negligible effect.
- Dangling or duplicate references are invalid.
- The number of references does not compound the aggregate score. This prevents list-length inflation until per-relationship overlap and diminishing-return rules are designed.

The engine verifies consistency with the supplied inventory; the caller remains responsible for the truth of the ownership declaration.

## 3. Scoring formula

### 3.1 Exact arithmetic

All active weights are positive integer basis points and must sum to `10000` within their formula path. Every active factor uses integer points from 0 through 4. Implementations must use integer or exact rational arithmetic for scoring and ranking decisions; binary floating-point approximations must not decide a boundary, tie, or rounding result.

The initial ordinary weights are:

| Factor | Weight (basis points) | Weight |
|---|---:|---:|
| Candidate age | 3000 | 30% |
| Ordinary urgency | 3000 | 30% |
| Perceived value | 2000 | 20% |
| Price comparison | 1000 | 10% |
| Owned-item effect | 1000 | 10% |

This makes age and urgency the primary signals while preserving meaningful but smaller contributions from the other three variables.

### 3.2 Non-urgent path

For date points `d`, ordinary urgency points `u`, perceived-value points `v`, price-comparison points `p`, and owned-item-effect points `o`, define:

```text
Q = 3000d + 3000u + 2000v + 1000p + 1000o
```

More generally, `Q` is the sum of each ordinary factor point multiplied by its effective ordinary weight. Because valid weights sum to 10000 and the maximum factor value is 4, `Q` is an integer from 0 through 40000. The exact fixed-point value for any valid version-1 ordinary band is:

```text
ordinary_raw_unscaled = ordinary_minimum
                      + (ordinary_maximum - ordinary_minimum) × Q / 40000
```

Under the initial band, this is equivalent to the following method score:

```text
ordinary_raw = 1 + 7 × Q / 40000
```

The path therefore occupies the inclusive band 1 through 8. Under the initial rules, the maximum full-range effects are 2.10 points for age, 2.10 for ordinary urgency, 1.40 for perceived value, 0.70 for price comparison, and 0.70 for owned-item effect.

The three age-boundary increases before rounding are:

| Boundary crossed | Factor-point increase | Method-score increase |
|---:|---:|---:|
| Day 7 | 1 | 0.525 |
| Day 30 | 2 | 1.050 |
| Day 240 | 1 | 0.525 |

### 3.3 Urgent path

The urgent calculation excludes age and the now-constant urgency label. It renormalizes the remaining ordinary weights to 50%, 25%, and 25%:

```text
Q_urgent = 5000v + 2500p + 2500o
urgent_raw = 9 + Q_urgent / 40000
```

More generally, the configurable fixed-point calculation is:

```text
urgent_raw_unscaled = urgent_minimum
                    + (urgent_maximum - urgent_minimum) × Q_urgent / 40000
```

The urgent path occupies the inclusive band 9 through 10. The unused interval between 8 and 9 is intentional. It makes the weakest urgent item visibly and mathematically higher than the strongest non-urgent item.

### 3.4 Rounding and authoritative score

The engine rounds a raw score to two decimal places with round-half-up. Because scores are positive, a value exactly halfway between two hundredths rounds toward the larger value.

The normative operation for either formula path is performed once, with no intermediate rounding:

```text
method_score.unscaled = round_half_up(
    band_minimum_unscaled
    + (band_maximum_unscaled - band_minimum_unscaled) × Q / 40000
)
method_score.scale = 100
```

The authoritative representation is fixed-point:

```json
{
  "unscaled": 956,
  "scale": 100
}
```

This represents `9.56`. The engine ranks on the authoritative rounded `unscaled` value, not on hidden precision. Diagnostics also expose the exact pre-round numerator and denominator.

Clamping must not be part of normal scoring. A valid rule set guarantees the 1–10 bounds structurally. If a defensive bound guard ever fires, diagnostics must report it as an engine or rule-set defect rather than hiding it.

### 3.5 Worked examples

A 30-day-old `priority` item with `medium` perceived value, price rating 4, and `medium` owned-item effect has points `d=3`, `u=4`, `v=2`, `p=3`, and `o=2`:

```text
Q = 3000(3) + 3000(4) + 2000(2) + 1000(3) + 1000(2)
  = 30000
ordinary_raw = 1 + 7(30000 / 40000) = 6.25
```

If the same non-date inputs are `urgent`:

```text
Q_urgent = 5000(2) + 2500(3) + 2500(2) = 22500
urgent_raw = 9 + 22500 / 40000 = 9.5625
method score = 9.56
```

## 4. Ranking and collection-relative result

### 4.1 Merit rank and presentation order

Items are grouped by their authoritative fixed-point method score.

- `global_rank` is a competition rank: `1 + the number of items with a strictly greater method score`.
- Equal method scores receive the same `global_rank` and `score_tie_size`.
- `presentation_order` is a unique 1-based position after sorting by method score descending and then by `candidate_id` ascending.
- Candidate ID breaks only presentation ties; it is never a merit signal.
- Input array order must not affect scores, ranks, relative scores, or presentation order.

Identifiers are restricted to lowercase ASCII so ascending comparison is language-neutral.

### 4.2 Collection-relative score

The collection-relative result is a tie-aware midpoint percentile expressed in integer basis points from 0 through 10000.

For a collection of size `N`, let:

- `below` be the number of items with a lower authoritative method score; and
- `equal` be the number of items with the same authoritative method score, including the current item.

Then:

```text
if N = 1:
    relative_bp = 5000
otherwise:
    relative_bp = round_half_up_to_integer(
        10000 × (2 × below + equal - 1) / (2 × (N - 1))
    )
```

A unique best item receives 10000, a unique worst item receives 0, and an all-equal collection receives 5000 for every item. A singleton receives the neutral value 5000 because no relative comparison exists. Tied items always receive the same relative score.

## 5. Pure engine interface

The public language-neutral JSON boundary is:

```text
evaluate_json(document_utf8: bytes)
    -> EvaluationResultV1 | ValidationFailureV1
```

`evaluate_json` performs strict UTF-8 decoding, JSON syntax parsing, duplicate-object-key detection, schema validation, and evaluation. An implementation may expose a second internal boundary after successful parsing:

```text
evaluate_value(value: JsonValue)
    -> EvaluationResultV1 | ValidationFailureV1
```

`evaluate_value` cannot emit `INVALID_JSON` or `DUPLICATE_OBJECT_KEY`; those belong to the public raw-document adapter.

The call is pure and all-or-nothing:

- It performs no filesystem, network, clock, random, UUID, database, or environment reads.
- It generates no IDs, dates, or timestamps.
- A valid request returns a complete result for the full collection.
- An invalid request returns ordered validation errors and no partial scores or ranks.
- Repeating the same complete raw request on the same engine build produces byte-equivalent canonical result content.

## 6. Evaluation request contract

### 6.1 Top-level shape

```json
{
  "document_type": "purchase_priority.evaluation_request",
  "schema_version": 1,
  "evaluation_date": "2026-08-31",
  "owned_items": [],
  "candidates": [],
  "effective_rules": {}
}
```

This is a structural skeleton, not a valid request fixture: a valid request must populate `candidates` and `effective_rules`. Every top-level property is required. `candidates` must contain at least one item. Unknown properties are invalid rather than ignored.

The full effective rule body is inline. A version, name, path, or hash without the body is insufficient for reproduction.

### 6.2 Identifier format

Every candidate ID, owned-item ID, rule-set ID, and revision must match:

```text
^[a-z0-9][a-z0-9._:-]{0,63}$
```

Candidate IDs must be unique, and owned-item IDs must be unique. The two collections use separate namespaces.

### 6.3 Owned-item shape

```json
{
  "owned_item_id": "owned.car",
  "title": "Car"
}
```

Both properties are required. `title` must be a non-empty Unicode string. Unknown properties are invalid.

### 6.4 Candidate shape

```json
{
  "candidate_id": "candidate.tires",
  "date_added": "2026-08-30",
  "metadata": {
    "title": "Replacement tires",
    "purchase_source": null,
    "cost": null,
    "justification": "Temporary repair is not a durable fix."
  },
  "inputs": {
    "urgency": "urgent",
    "perceived_value": "high",
    "price_comparison": {
      "rating": 4,
      "basis": "exact_product"
    },
    "owned_item_effect": {
      "rating": "high",
      "owned_item_ids": ["owned.car"]
    }
  }
}
```

Every shown candidate property is required. Unknown properties are invalid.

All strings must contain valid Unicode scalar values; unpaired UTF-16 surrogate code points are invalid. Calendar years are limited to `0001` through `9999`. Every JSON integer must lie in the interoperable exact range `-9007199254740991` through `9007199254740991`, with the narrower field constraints below taking precedence.

Metadata rules:

- `title` is a non-empty string.
- `purchase_source` is `null` or an object containing exactly the required nullable `label` and `url` strings. A non-null URL must be absolute.
- `cost` is `null` or an object containing exactly non-negative safe integer `amount_minor`, integer `minor_unit_digits` from 0 through 3, and a three-uppercase-letter `currency` code. Cost is never represented with a binary floating-point amount.
- `justification` is `null` or a non-empty string in version 1. It is preserved but not interpreted or scored.

Active-input rules:

- Every active input and nested property shown above is required and non-null.
- Enums are exact, lowercase values; the engine performs no trimming, case folding, coercion, or defaults.
- `urgency` is exactly `convenience`, `request`, `priority`, or `urgent`; `perceived_value` and `owned_item_effect.rating` are exactly `low`, `medium`, or `high`.
- `price_comparison.rating` must be an integer from 1 through 5.
- `price_comparison.basis` is exactly `exact_product`, `close_substitute`, or `category_typical`.
- `owned_item_ids` contains unique IDs only, and every ID must exist in the top-level inventory.
- `medium` or `high` owned-item effect with an empty reference list is invalid.

### 6.5 Initial effective rule set

Every request includes a complete object with this version-1 structure and initial content:

```json
{
  "rules_schema_version": 1,
  "rule_set_id": "initial-v1",
  "revision": "1",
  "formula_kind": "weighted_rescale_v1",
  "day_count_convention": "calendar_date_difference",
  "date_tiers": [
    {"tier_id": "new", "min_days": 0, "max_days_exclusive": 7, "factor_points": 0},
    {"tier_id": "week", "min_days": 7, "max_days_exclusive": 30, "factor_points": 1},
    {"tier_id": "month", "min_days": 30, "max_days_exclusive": 240, "factor_points": 3},
    {"tier_id": "eight_months", "min_days": 240, "max_days_exclusive": null, "factor_points": 4}
  ],
  "ordinary_urgency_points": {
    "convenience": 0,
    "request": 2,
    "priority": 4
  },
  "subjective_level_points": {
    "low": 0,
    "medium": 2,
    "high": 4
  },
  "price_rating_points": [0, 1, 2, 3, 4],
  "ordinary_weights_bp": {
    "date": 3000,
    "urgency": 3000,
    "perceived_value": 2000,
    "price_comparison": 1000,
    "owned_item_effect": 1000
  },
  "urgent_strategy": "reserved_band_exclude_date",
  "urgent_weights_bp": {
    "perceived_value": 5000,
    "price_comparison": 2500,
    "owned_item_effect": 2500
  },
  "score_scale": 100,
  "score_bands_unscaled": {
    "ordinary": {"minimum": 100, "maximum": 800},
    "urgent": {"minimum": 900, "maximum": 1000}
  },
  "rounding_mode": "half_up",
  "ranking": {
    "score_basis": "rounded_method_score",
    "rank_method": "competition",
    "presentation_tie_breaker": "candidate_id_ascending"
  },
  "collection_relative": {
    "method": "midrank_percentile_bp",
    "minimum": 0,
    "maximum": 10000,
    "singleton": 5000
  },
  "owned_item_aggregation": "single_aggregate_no_reference_count_bonus",
  "justification_adjustment": {
    "enabled": false
  }
}
```

Session experiments may change thresholds, encodings, positive weights, or bands only within the supported formula and invariants. They must use a new rule-set ID or revision, and the changed full body must accompany the request.

A version-1 rule set is invalid unless:

- all required fields and exact enum keys exist and no unknown fields exist;
- `rules_schema_version` is `1`, and `formula_kind`, `day_count_convention`, `urgent_strategy`, `rounding_mode`, `ranking`, `collection_relative`, `owned_item_aggregation`, and `justification_adjustment` exactly equal the supported version-1 constants shown above;
- exactly the four unique date tier IDs exist in the shown semantic order; their integer ranges are sorted by `min_days`, start at 0, are contiguous and non-overlapping, and cover every non-negative safe-integer age; only the last upper bound is `null`; and their integer factor points strictly increase from 0 to 4;
- ordinary urgency and subjective-level objects contain exactly every required key, use integer points, strictly increase in the documented order, start at 0, and end at 4;
- `price_rating_points` contains exactly five integer elements, array index `rating - 1` supplies the rating's points, and the values strictly increase from 0 to 4;
- all active ordinary weights are positive integers and sum to 10000;
- all urgent weights are positive integers and sum to 10000;
- every score-band endpoint is an integer fixed-point unit from 100 through 1000, and each band has `minimum < maximum`;
- the score scale is exactly 100 and rounding is exactly half-up;
- the urgent minimum is strictly greater than the ordinary maximum;
- `collection_relative` is exactly `{"method":"midrank_percentile_bp","minimum":0,"maximum":10000,"singleton":5000}`; and
- justification adjustment remains exactly `{"enabled":false}`.

Changing the formula kind, tie semantics, adjustment pipeline, or supported variable vocabulary requires a later schema or contract version rather than an unrecognized version-1 rule value.

## 7. Success result contract

The success document has this structure. Only `snapshot.request` is abbreviated below; a real result contains the complete validated request there.

```json
{
  "document_type": "purchase_priority.evaluation_result",
  "schema_version": 1,
  "status": "ok",
  "calculation": {
    "collection_size": 1,
    "items": [
      {
        "candidate_id": "candidate.tires",
        "priority_band": "urgent",
        "method_score": {"unscaled": 994, "scale": 100},
        "global_rank": 1,
        "rank_out_of": 1,
        "score_tie_size": 1,
        "presentation_order": 1,
        "collection_relative_score_bp": 5000
      }
    ]
  },
  "diagnostics": {
    "items": [
      {
        "candidate_id": "candidate.tires",
        "age_days": 1,
        "date_tier_id": "new",
        "triggered_date_boundary_days": null,
        "input_values": {
          "urgency": "urgent",
          "perceived_value": "high",
          "price_comparison_rating": 4,
          "price_comparison_basis": "exact_product",
          "owned_item_effect_rating": "high"
        },
        "factor_points": {
          "date": 0,
          "ordinary_urgency": null,
          "perceived_value": 4,
          "price_comparison": 3,
          "owned_item_effect": 4
        },
        "component_weights_bp": {
          "date": 0,
          "urgency": 0,
          "perceived_value": 5000,
          "price_comparison": 2500,
          "owned_item_effect": 2500
        },
        "component_contribution_numerators": {
          "date": 0,
          "urgency": 0,
          "perceived_value": 20000,
          "price_comparison": 7500,
          "owned_item_effect": 10000
        },
        "formula_path": "urgent",
        "priority_band": "urgent",
        "weighted_factor": {"numerator": 37500, "denominator": 40000},
        "score_band_unscaled": {"minimum": 900, "maximum": 1000},
        "unrounded_score_unscaled": {"numerator": 39750000, "denominator": 40000},
        "method_score": {"unscaled": 994, "scale": 100},
        "triggered_rule_ids": [
          "formula:weighted_rescale_v1",
          "date_tier:new",
          "urgency:urgent",
          "urgent_strategy:reserved_band_exclude_date",
          "owned_item_aggregation:single_aggregate_no_reference_count_bonus",
          "justification_adjustment:disabled"
        ],
        "resolved_owned_item_ids": ["owned.car"],
        "ranking": {
          "global_rank": 1,
          "score_tie_size": 1,
          "presentation_order": 1,
          "id_tie_break_used": false
        },
        "justification_adjustment_applied": false,
        "bounds_guard_fired": false
      }
    ]
  },
  "snapshot": {
    "request": {}
  },
  "integrity": {
    "rules_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "request_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "calculation_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "diagnostics_sha256": "0000000000000000000000000000000000000000000000000000000000000000"
  }
}
```

The zero hashes are shape placeholders, not the hashes of the abbreviated example. A real result uses 64 lowercase hexadecimal characters computed from its content.

Every shown result and diagnostic property is required, and unknown properties are invalid in version 1. `calculation.items` and `diagnostics.items` are both sorted by `presentation_order`. `snapshot.request` is a deep copy of the complete validated request, including all candidates, metadata, owned items, and the effective rule body. A consumer must never reconstruct a historical result from a current rules file.

Each diagnostics item is generated from the same intermediate values as its calculation item. Its fields have these exact semantics:

- `triggered_date_boundary_days` is `null` for `new` and otherwise equals the selected tier's inclusive `min_days`.
- `factor_points.date` is still derived on the urgent path, while `factor_points.ordinary_urgency` is `null` because `urgent` has no ordinary encoding.
- Inactive urgent-path date and urgency weights and contributions are zero. All component contribution numerators sum to `weighted_factor.numerator`; its denominator is exactly 40000.
- `unrounded_score_unscaled` is the exact rational fixed-point value before the single rounding operation. Its numerator is `band_minimum × 40000 + (band_maximum - band_minimum) × weighted_factor.numerator`, and its denominator is 40000.
- `resolved_owned_item_ids` is deduplicated by validation and sorted by ID ascending for diagnostics.
- `ranking.id_tie_break_used` is true exactly when `score_tie_size > 1`.
- `bounds_guard_fired` must be false for a valid rule set; true indicates an engine defect that must be surfaced.

`triggered_rule_ids` uses this exact order and vocabulary:

1. `formula:<formula_kind>`;
2. `date_tier:<tier_id>`;
3. `urgency:<input label>`;
4. `urgent_strategy:<urgent_strategy>` on the urgent path only;
5. `owned_item_aggregation:<owned_item_aggregation>`; and
6. `justification_adjustment:disabled`.

The following result invariants are mandatory:

- `calculation.collection_size`, both item-array lengths, and the request candidate count are equal.
- Every request candidate ID appears exactly once in each result item array.
- Every `rank_out_of` equals collection size.
- `presentation_order` values are exactly the permutation 1 through collection size.
- Each score scale equals `effective_rules.score_scale`.
- `priority_band` and `formula_path` are exactly `ordinary` for non-urgent input and `urgent` for urgent input.
- Each diagnostic candidate, score, rank, tie size, and presentation order equals its calculation counterpart.
- Diagnostics do not depend on input array order; the separate deep-copied request snapshot intentionally preserves original order.
- Every integrity value matches `^[0-9a-f]{64}$` and equals the hash of its specified scope.

The hashes are SHA-256 over the UTF-8 bytes of the corresponding parsed JSON value serialized with the JSON Canonicalization Scheme:

- `rules_sha256` hashes `snapshot.request.effective_rules`;
- `request_sha256` hashes `snapshot.request`;
- `calculation_sha256` hashes `calculation`; and
- `diagnostics_sha256` hashes `diagnostics`.

Parsers must reject duplicate JSON object keys before canonicalization.

## 8. Validation failure contract

An invalid request produces no snapshot, calculation, ranks, or partial item results:

```json
{
  "document_type": "purchase_priority.validation_failure",
  "schema_version": 1,
  "status": "invalid",
  "errors": [
    {
      "code": "DANGLING_OWNED_ITEM_REFERENCE",
      "path": "/candidates/0/inputs/owned_item_effect/owned_item_ids/0",
      "message": "Owned item 'owned.car' is not present in owned_items."
    }
  ]
}
```

The failure document contains exactly the four shown top-level properties, and `errors` is non-empty. Its `schema_version` identifies the version-1 response contract and does not echo an unsupported input version. Every error has exactly the three shown string properties; unknown properties are invalid. `path` uses JSON Pointer, with the empty string `""` denoting the document root. `code` and `path` are normative for callers. `message` is required deterministic explanatory text but is informational; callers must not branch on it.

Version 1 defines exactly these stable codes:

- `INVALID_JSON`
- `DUPLICATE_OBJECT_KEY`
- `UNSUPPORTED_SCHEMA_VERSION`
- `UNKNOWN_FIELD`
- `MISSING_REQUIRED_FIELD`
- `TYPE_MISMATCH`
- `INVALID_FORMAT`
- `OUT_OF_RANGE`
- `UNKNOWN_ENUM_VALUE`
- `DUPLICATE_ID`
- `DUPLICATE_REFERENCE`
- `DANGLING_OWNED_ITEM_REFERENCE`
- `INCONSISTENT_OWNED_ITEM_EFFECT`
- `DATE_ORDER_INVALID`
- `INVALID_RULE_SET`
- `RULE_WEIGHT_SUM_INVALID`
- `RULE_CONFLICT`

Validation is collect-all within independently valid branches and follows these deterministic stages:

1. Strict UTF-8 and JSON parsing. Invalid encoding or grammar returns exactly one root `INVALID_JSON` error. If grammar is valid but object keys are duplicated, return one `DUPLICATE_OBJECT_KEY` per duplicate property path and do not continue to schema validation.
2. Structural validation. Collect missing fields, unknown fields, and type mismatches. A missing or incorrectly typed parent suppresses all descendant checks, while valid sibling branches continue. A correctly typed but unsupported top-level schema version produces `UNSUPPORTED_SCHEMA_VERSION` and suppresses all version-specific later stages.
3. Scalar validation. On structurally valid values, use `UNKNOWN_ENUM_VALUE` for a closed vocabulary, `INVALID_FORMAT` for IDs, dates, currency codes, URLs, or Unicode scalar validity, and `OUT_OF_RANGE` for a correctly typed numeric value outside its allowed range. These categories do not overlap for one scalar failure.
4. Identity and relationship validation. Check duplicate IDs, duplicate references, dangling owned-item references, date order, and owned-effect consistency.
5. Rule-set validation. Emit the most specific rule code available. `INVALID_RULE_SET` is the fallback only when neither `RULE_WEIGHT_SUM_INVALID` nor `RULE_CONFLICT` describes the failure.

Duplicate `(path, code)` pairs are suppressed. After all applicable stages, errors are sorted by path ascending and then code ascending; uniqueness makes a tertiary sort unnecessary. No later stage runs inside a branch whose prerequisite failed.

## 9. Persistence and immutability boundary

Persistence is a host responsibility, not part of the pure scoring function. The version-1 append-only record has exactly this shape; the empty `result` below abbreviates the required complete success result:

```json
{
  "document_type": "purchase_priority.evaluation_record",
  "schema_version": 1,
  "record_id": "evaluation.20260831.0001",
  "recorded_at": "2026-08-31T14:03:27.123Z",
  "engine": {
    "name": "purchase-priority-engine",
    "version": "0.1.0",
    "source_revision": "abcdef123456"
  },
  "result": {}
}
```

Every property is required and unknown properties are invalid. `record_id` uses the common lowercase identifier format. `recorded_at` is a host-supplied UTC RFC 3339 timestamp with exactly three fractional-second digits and a terminal `Z`. The three engine provenance strings are non-empty ASCII strings of at most 128 characters. `result` is one complete valid `EvaluationResultV1`; `result.snapshot.request` is the sole stored request copy, avoiding two snapshots that could disagree. Validation failures are not evaluation records in version 1 and may be logged separately by the host.

Record IDs, timestamps, and engine provenance are excluded from request, rule, calculation, and diagnostic hashes. Creating a record must be atomic and create-only: a duplicate record ID fails rather than overwriting an earlier evaluation. Hashes detect content changes but do not make storage immutable by themselves.

Changing a candidate input, captured metadata, justification, evaluation date, or effective rule body creates a new full-collection evaluation record. Historical records never resolve rules, items, or metadata by reference to mutable current files.

The host also enforces cross-record invariants that a stateless engine cannot:

- an existing candidate ID retains its original `date_added`;
- changing an ID creates a new candidate identity rather than renaming an existing historical identity; and
- one `(rule_set_id, revision)` pair can map to only one `rules_sha256` across all records.

## 10. Required implementation properties

The engine test suite must verify at least:

- deterministic repeatability for an identical complete request;
- calculation and diagnostics independence from candidate, owned-inventory, and owned-reference input array order; the deep-copied snapshot and `request_sha256` intentionally preserve and therefore reflect original request order;
- strict UTF-8, malformed JSON, and duplicate-object-key behavior at the raw-document boundary;
- rejection of every missing active input and every unknown field or enum;
- rejection of every invalid or unsupported effective rule invariant;
- date format, date ordering, and inclusive behavior at days 7, 30, and 240;
- 1.00–8.00 non-urgent bounds and 9.00–10.00 urgent bounds under the initial rules;
- unconditional urgent precedence;
- non-decreasing scores for every favorable input increase;
- age invariance on the urgent path;
- no owned-item bonus without a valid declared reference for `medium` or `high`;
- no score increase from adding more owned-item references at the same aggregate rating;
- exact round-half-up behavior;
- competition ranks, deterministic presentation order, and equal relative scores for ties;
- singleton and all-equal relative scores of 5000;
- metadata changes leaving calculation and scoring diagnostics unchanged while changing the preserved request snapshot and request hash;
- complete effective rules in the returned snapshot;
- every result count, membership, ordering, score, diagnostic, and snapshot invariant in section 7;
- stable, deterministically ordered validation failures with no partial calculations; and
- canonical request, rules, calculation, and diagnostics hashes.

## 11. Explicitly deferred decisions

The following are outside version 1 and do not block implementation:

- the perceived-value questionnaire and its scientific basis;
- automated comparison research or a stricter standardized online comparison set;
- per-owned-item relationship strengths, overlap, and diminishing returns;
- justification reason taxonomy, evidence schema, adjustment weights, and adjustment precedence;
- calendar-month rather than fixed-day aging;
- exceptions to urgent precedence;
- filtered comparison scopes;
- account, role, diagnostic-visibility, UI, and external-integration behavior; and
- implementation language and deployment architecture behind the contract.
