# 0002: Pack selection with estimated word error rates

**Status:** accepted

The plan scored packs with WER 0/1 where the catalog had no published number, which made an
unknown pack look better than a measured one.

**Decision:** unknown WERs are estimated (`UNKNOWN_WER_DEDICATED` = 8.0 %, `UNKNOWN_WER_MULTI`
= 10.0 %, in `limits.rs`). Selection enumerates subsets of the candidate packs (at most 14) that
cover every language, routes each language to the best pack in the subset, and ranks subsets by
pack count, then summed WER, then download size; _prefer accuracy_ ranks by summed WER first.

**Results:** `en` → `en-ru-uk`; `en + fa` → `en-fa`; `en + fa + de` → `en-fa` + `fr-de`
(62.4 MB); `de` → `fr-de`; prefer-accuracy `en + fa` → `en-ru-uk` + `fa`.
