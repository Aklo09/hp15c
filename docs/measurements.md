# Measurements on a real HP-15C

Raw results measured by the user on an original HP-15C (not the Limited Edition or Collector's Edition). They are the evidence for behavior that the Handbooks leave open; `docs/decisions.md` says which rule each one settles, and the tests cite them. Results recorded in GitHub issues (#5, #11–#16) are not repeated here.

## ∫ (2026-12-06)

Four integrand subroutines, each counting its own evaluations in R0 before computing f:

| Label | f | Keys | Listing |
|---|---|---|---|
| 1 | 1 | `f LBL 1`, `1`, `STO + 0`, `g RTN` | `42,21, 1`, `1`, `44,40, 0`, `43 32` |
| 0 | cos(sin θ) | `f LBL 0`, `1`, `STO + 0`, `R↓`, `SIN`, `COS`, `g RTN` | `42,21, 0`, `1`, `44,40, 0`, `33`, `23`, `24`, `43 32` |
| 2 | eˣ | `f LBL 2`, `1`, `STO + 0`, `R↓`, `eˣ`, `g RTN` | `42,21, 2`, `1`, `44,40, 0`, `33`, `12`, `43 32` |
| 3 | cos(θ − sin θ) | `f LBL 3`, `1`, `STO + 0`, `R↓`, `SIN`, `−`, `COS`, `g RTN` | `42,21, 3`, `1`, `44,40, 0`, `33`, `23`, `30`, `24`, `43 32` |

Each run, in RAD mode: set the display format, `0 STO 0`, `0 ENTER` and the upper limit (`g π` or `1`), then `f ∫` and the label. X and Y are read from the display and, as ten mantissa digits, by holding `f CLEAR PREFIX`; the count is `RCL 0`.

| # | Label, limits | Format | X shown | X digits | Y shown | Y digits | Count |
|---|---|---|---|---|---|---|---|
| 1 | 1, [0, 1] | FIX 4 | `1.0000` | 1000000000 | `0.0001` | 5000050000 | 7 (measured again; see note) |
| 2 | 0, [0, π] | FIX 4 | `2.4040` | 2404005432 | `0.0002` | 1570801327 | 15 (measured again; see note) |
| 3 | 0, [0, π] | SCI 2 | `2.40 00` | 2404005432 | `1.57 -03` | 1570796827 | 15 |
| 4 | 0, [0, π] | SCI 6 | `2.403939 00` | 2403939431 | `1.575796 -07` | 1575796329 | 63 |
| 5 | 2, [0, 1] | SCI 2 | `1.72 00` | 1718146601 | `5.00 -03` | 5000000500 | 7 |
| 6 | 2, [0, 1] | SCI 5 | `1.71828 00` | 1718281829 | `5.00050 -06` | 5000500001 | 31 |
| 7 | 2, [0, 1] | SCI 9 | `1.718281 00` | 1718281829 | `1.000000 -09` | 1000000001 | 63 |
| 8 | 3, [0, π] | SCI 2 | `1.38 00` | 1382182017 | `1.88 -03` | 1882646098 | 15 |
| 9 | 3, [0, π] | SCI 4 | `1.3825 00` | 1382459676 | `1.7091 -05` | 1709143293 | 63 |
| 10 | 0, [0, π] | FIX 3 | `2.404` | 2404005432 | `0.002` | 1570796827 | 15 |
| 11 | 0, [0, π] | FIX 5 | `2.40394` | 2403939766 | `0.00002` | 1570846327 | 31 |
| 12 | 0, [0, π] | SCI 3 | `2.404 00` | 2404005432 | `1.571 -04` | 1570801327 | 15 |
| 13 | 0, [0, π] | SCI 4 | `2.4039 00` | 2403939766 | `1.5708 -05` | 1570846327 | 31 |
| 14 | 0, [0, π] | SCI 5 | `2.40394 00` | 2403939437 | `1.57130 -06` | 1571296329 | 63 |
| 15 | 2, [0, 1] | FIX 4 | `1.7183` | 1718281172 | `0.0001` | 5000050000 | 15 |
| 16 | 3, [0, π] | FIX 4 | `1.3825` | 1382459022 | `0.0002` | 1570801327 | 31 |

Runs 10–16 were measured on 2026-12-07.

Note on runs 1 and 2: the counter was not reset before them, so they first read 29 and 22. Measured again with R0 reset, run 1 takes 7 samples. Run 2 was first read as 31 on the second try; a third measurement gives 15, which agrees with run 12 (SCI 3), whose δ for this integrand is the same as FIX 4's.

Observations, before any model is fitted:
- **The uncertainty is the integral of δ plus half a unit in the 10th digit of the result.** In every run whose δ is constant over the interval, Y exceeds ∫δ dx by 5E−10, which is half a unit in the last place of a result between 1 and 10: run 1 gives 5E−5 + 5E−10, run 2 π·5E−5 + 5E−10, run 3 π·5E−4 + 5E−10, run 4 π·5E−8 + 5E−10, runs 5–7 5E−3, 5E−6 and 5E−10, each + 5E−10.
- **The format only matters through δ:** FIX n and SCI n − 1 give the same δ when every f(x) has exponent −1, and the pairs measured (runs 3 and 10, 2 and 12, 11 and 13) agree in every digit.
- **SCI 9 still counts:** δ = 0.5×10⁻⁹ in run 7, so the uncertainty is 1E−9, smaller than SCI 5's.
- **Stopping points:** cos(sin θ) stops after 15 samples in SCI 2 (and FIX 3, SCI 3) with 2.404005432, which is 6.6E−5 from the true 2.403939431; SCI 6 needs 63 samples and gives the true value. eˣ in SCI 2 stops at the minimum of 7 samples, with 1.718146601 (true 1.718281828).
