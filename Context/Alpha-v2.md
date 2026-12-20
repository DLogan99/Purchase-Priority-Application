# PPA alpha v2

## Scope

Alpha v2 adds guided scoring by category to the offline Linux desktop application. The register remains compact. The add/edit dialog collects category ratings and score details explain the result. Visual refinement remains Alpha v3 work.

## Scoring

Rate each necessity domain from 0 to 5 for the residual disruption of going without the minimum adequate purchase over the next 30 days, after using adequate alternatives. The domains are basic needs, health and safety, essential transport, work and education, household and care, and other.

Rate each want domain from 0 to 5 for discretionary satisfaction independent of necessity or deadline. The domains are hobby and enjoyment, convenience, comfort, learning, social value, and other.

The highest necessity rating becomes N and the highest want rating becomes W. Taking the maximum avoids counting one benefit more than once across overlapping domains. Urgency U comes from time until action after elapsed and lead days, using the existing time bands. The default score is 50N + 30U + 20W. Categories do not add separate weighted points.

Delay consequence and adequate alternatives remain evidence. Zero N and W with no delay consequence is skipped. A positive delay consequence flags review when both N and W are zero. Price affects affordability through budget selection.

These scales, weights and time bands are provisional design choices. [HM Treasury MCDA guidance](https://www.gov.uk/government/publications/green-book-supplementary-guidance-use-of-multi-criteria-decision-analysis/use-of-multi-criteria-decision-analysis-in-options-appraisal-of-economic-cases) supports explicit scales and consideration of overlap. [OpenStax consumer choices](https://openstax.org/books/principles-microeconomics-3e/pages/6-key-concepts-and-summary) provides conceptual background.

## Recommendations

The register shows Buy now, Wait, Avoid or Review independently of budget allocation. Buy now requires N of 4–5 or N of at least 2 with U of 4–5. Other beneficial items wait. Zero N and W means Avoid unless positive delay evidence calls for Review. When a configured budget defers an item for cost or a missing price, its recommendation becomes Wait. Only intrinsic Buy now candidates reserve budget funds. The separate budget column explains allocation. These are provisional rules for Alpha v2.

## Storage

Version 4 stores category ratings. Earlier snapshots retain their original scores by placing each legacy rating in the corresponding Other category. Review those values when editing an older item.

## Verification and release

Follow AGENTS.md for approvals and testing. New tests require human approval. Human review is required before merging to master.
