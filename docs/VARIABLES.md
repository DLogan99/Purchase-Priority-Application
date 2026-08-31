# Purchase Priority Application: Variable Catalog

Last updated: 2026-08-31

This document is the complete current source of truth for scoring variables, non-scoring item fields, shared input conventions, initial-prototype behavior, and deferred variable decisions. The exact version-1 formula and machine-facing contract are defined in `docs/SCORING_ENGINE_SPEC.md`.

## Status terms

- **Confirmed**: directly specified or approved by the user.
- **Initial v1**: accepted as a versioned implementation choice for the first prototype; it may be calibrated in a later rule revision without reopening the underlying requirement.
- **Provisional**: inferred so prototype design can proceed; expected to be refined.
- **Deferred**: deliberately excluded from the current baseline model.

## Shared conventions

### Required inputs — Confirmed

Every active scoring variable is required. An evaluation containing a missing active variable should fail validation rather than silently substitute a neutral value, default, or penalty.

### Input scales — Confirmed with Initial v1 allocation

- Prefer the words `low`, `medium`, and `high` where a three-level subjective judgment is sufficient.
- Use a numeric `1` through `5` response where a question needs more granularity or the three words would be ambiguous.
- The Initial v1 common catalog encoding is `low = 1`, `medium = 3`, and `high = 5`. The formula subtracts one, producing exact factor points `0`, `2`, and `4`; a minimum response therefore contributes zero rather than an automatic bonus.
- For a normal 1-5 question, `1` means the lowest or least favorable response and `5` means the highest or most favorable response. Any future reverse-scored question must declare that behavior explicitly.
- Urgency retains its custom four-label vocabulary because `urgent` has special override behavior.
- Date is derived from dates rather than directly rated by the user.

The allocation below is fixed for contract version 1. A later questionnaire may change its own response vocabulary behind a versioned derived-variable contract.

### Final score — Confirmed

- The finalized purchase-priority score is bounded to the inclusive range `1` through `10`.
- The larger range is intended to preserve a visible distinction between genuinely urgent purchases and strongly desired but non-urgent purchases.
- The Initial v1 authoritative score is fixed-point hundredths and is displayed to two decimal places using round-half-up.
- The stable method score remains distinct from collection-relative rank and the normalized collection-relative score.

## Scoring variables

### 1. Date / candidate age

**Purpose — Confirmed**

Increase an item's purchase priority when it has remained unpurchased for a meaningful length of time. The increase is step-like rather than a single linear age bonus, with large increases after one week, one month, and eight months.

**Input — Initial v1**

- `date_added`: an ISO calendar date assigned when the candidate is first added to the application.
- `evaluation_date`: an ISO calendar date stored with each evaluation run.
- `age_days`: the whole-calendar-day difference between `evaluation_date` and `date_added`.
- Editing an item does not reset `date_added`. Removing and later creating a genuinely new candidate creates a new date.
- A future `date_added` is invalid. The storage layer, rather than the stateless evaluator, enforces immutability across item revisions.

This interpretation uses the list-entry date because no separate first-desired or need-by date has been defined.

**Thresholds — Confirmed concept, Initial v1 exact boundaries**

| Age at evaluation | Derived tier | Initial v1 catalog encoding | Formula points |
|---|---:|---:|---:|
| 0-6 days | 0: new | 1 | 0 |
| 7-29 days | 1: at least one week | 2 | 1 |
| 30-239 days | 2: at least one month | 4 | 3 |
| 240+ days | 3: at least eight months | 5 | 4 |

For version 1, one month is interpreted as 30 days and eight months as 240 days. The thresholds are inclusive: the increase applies on days 7, 30, and 240. Calendar-month arithmetic is deferred.

**Urgency interaction — Confirmed**

An `urgent` item bypasses ordinary date importance. Version 1 excludes age from the urgent formula rather than treating the item as artificially old.

### 2. Urgency

**Purpose — Confirmed**

Represent how time-sensitive the purchase is. The application is not intended to appraise true emergencies; those should be handled without consulting the system.

**Input labels — Confirmed**

- `urgent`
- `priority`
- `request`
- `convenience`

**Initial v1 interpretation**

| Label | Initial meaning | Catalog encoding | Formula points |
|---|---|---:|---:|
| `urgent` | Must happen now or very soon because delay has a concrete adverse consequence | Special | Protected 9-10 band |
| `priority` | Should be addressed ahead of ordinary wants, but is not an immediate necessity | 5 | 4 |
| `request` | A wanted or requested purchase with ordinary time sensitivity | 3 | 2 |
| `convenience` | Primarily improves comfort, ease, or optional capability | 1 | 0 |

`urgent` forces the item into the 9-10 method-score band regardless of age; every non-urgent item is confined to 1-8. Perceived value, price comparison, and owned-item effect order urgent items when their scores differ. Equal scores share a merit rank, and a stable identifier resolves only their presentation order.

Example supplied by the user: replacement tires following a temporary patch repair can be `urgent` and move to the top even if the item was only just entered.

### 3. Perceived value

**Purpose — Confirmed**

Represent what the individual believes the product should be worth in the priority calculation.

**Current input — Initial v1**

- Direct required response: `low`, `medium`, or `high`.
- Catalog encoding: `1`, `3`, or `5`; formula points: `0`, `2`, or `4`.

**Future direction — Confirmed concept**

Replace the direct self-rating with a series of questions that derives perceived value from sound human principles. The user's original wording was "physiological principles"; whether the intended discipline is physiological, psychological, behavioral-economic, or a combination remains unresolved.

The future questionnaire may use different response wording and 1-5 items. It must remain deterministic and explain how responses produce the derived perceived-value result. Its scientific basis is explicitly deferred and does not block version 1.

### 4. Price comparison

**Purpose — Confirmed**

Represent how favorable the candidate purchase appears compared with other products online. The user enters the comparison for now; the prototype performs no external lookup or enrichment.

**Current input — Initial v1**

A required 1-5 value is used instead of `low`/`medium`/`high` so that "low" cannot be confused between a low price and a low-quality deal.

| Value | Initial anchor | Formula points |
|---:|---|---:|
| 1 | Much worse or more expensive than the declared online comparison | 0 |
| 2 | Somewhat worse or more expensive | 1 |
| 3 | Roughly typical | 2 |
| 4 | Somewhat better or less expensive | 3 |
| 5 | Much better or less expensive | 4 |

The input also declares a comparison basis: `exact_product`, `close_substitute`, or `category_typical`, in that order of preference when credible data exists. The basis is traced but does not alter points in version 1. Automated research and a stricter standardized comparison set are deferred. If no credible rating can be supplied, validation fails rather than defaulting to neutral.

### 5. Effect on other items owned by the user

**Purpose — Confirmed**

Increase a candidate's value when purchasing it also preserves, unlocks, improves, or increases the usefulness of something the user already owns. No benefit should be awarded for an affected item the user does not own.

Example supplied by the user: tires can add substantial value to a car the user owns, but not to a car the user does not own.

**Current input — Initial v1**

- Direct required response: `low`, `medium`, or `high`.
- `low` includes no meaningful effect because all active variables must be supplied and maps to zero formula points.
- Catalog encoding: `1`, `3`, or `5`; formula points: `0`, `2`, or `4`.
- Each evaluation declares an owned-item inventory. `medium` and `high` require at least one valid reference to that inventory; `low` may use an empty list.
- Multiple references do not add multiple bonuses. Only the aggregate response scores in version 1.

**Future structure — Provisional**

The eventual model may record a strength for each relationship. It will need rules for overlap and diminishing returns. Version 1 references owned items only to establish the aggregate response's declared ownership basis and deliberately does not score relationship count.

## Item fields excluded from baseline scoring

These fields are captured but do not contribute directly to the baseline score at this stage:

- **Product title**: identifies the candidate.
- **Purchase location/link**: records where it may be purchased.
- **Cost**: recorded but excluded from baseline scoring. Price comparison is the active scoring signal instead.
- **Justification**: records why the user needs or wants the candidate.

Justification is metadata-only in contract version 1. The effective rule snapshot explicitly records that justification adjustment is disabled. A later deterministic, structured, evidence-based adjustment stage requires its own accepted taxonomy, evidence rules, precedence, and contract revision.

## Derived outputs

- **Stable method score**: collection-independent score on the 1-10 scale for the same item inputs, evaluation date, and effective rule set. Version 1 reserves 1-8 for non-urgent and 9-10 for urgent, represented in fixed-point hundredths.
- **Global rank**: competition rank among the complete supplied collection; equal method scores share a rank.
- **Presentation order**: unique score-descending order with candidate ID ascending as the deterministic tie-breaker.
- **Collection-relative result**: tie-aware midpoint percentile from 0 through 10000 basis points. A singleton or all-equal collection receives the neutral value 5000.
- **Diagnostic trace**: input encodings, derived date tier, rule activations, intermediate components, overrides, effective rule snapshot, and deterministic tie-break information. This is available under the troubleshooting layer rather than competing visually with the headline score.

## Validation implications

The eventual engine and tests must enforce at least these variable-level properties:

- Missing required scoring variables are rejected with field-specific errors.
- Unknown word labels and numeric values outside 1-5 are rejected.
- Final scores remain within 1-10.
- Identical items, dates, and rule versions produce identical outputs.
- Increasing a favorable input must not reduce the score unless an explicitly documented interaction rule applies.
- Crossing a date threshold must not reduce the score.
- `urgent` must outrank every non-urgent item, subject only to a future explicitly approved exception.
- `medium` or `high` owned-item effect without at least one valid reference into the supplied owned-item inventory is rejected.
- The count of referenced owned items cannot change the version-1 aggregate score.

## Information used to compile this catalog

This catalog incorporates all variable information supplied so far:

- Date should create large score increases after one week, one month, and eight months.
- Urgency uses the labels `urgent`, `priority`, `request`, and `convenience`; `urgent` overrides date and moves immediate non-emergency needs to the top.
- Perceived value initially reflects the individual's own judgment and will later be derived through a principled questionnaire.
- Price comparison is currently entered by the user based on other products online.
- Effects on already-owned items can raise priority when the candidate increases their value or usefulness.
- Product title, purchase link, cost, and justification are not baseline scoring variables for now.
- Inputs should prefer `low`/`medium`/`high`, use 1-5 for other questions, and require every active variable.
- The final purchase-priority score uses a 1-10 scale.
- Earlier project decisions require deterministic evaluation, global comparison, separate stable and relative results, structured justification adjustments, immutable evaluation snapshots, and full troubleshooting diagnostics.

## Deferred post-prototype decisions

- Define the future perceived-value questionnaire and its scientific basis.
- Decide whether a later version standardizes one online comparison set or performs automated research.
- Define per-owned-item effect strengths, overlap, and diminishing returns.
- Define the structured justification taxonomy, evidence requirements, adjustment weights, and precedence.
- Decide whether fixed 30/240-day boundaries should become calendar-month arithmetic.
- Consider any future exception to unconditional urgent precedence.
- Calibrate the version-1 encodings and weights with representative real collections without changing historical rule snapshots.
