# Known differences from the HP-15C

This lists where the emulator is known to differ from the calculator, or where nobody has checked. "The firmware" means the original HP-15C firmware, run in a simulator. "Check 100" is a check in [hardware-checks.md](hardware-checks.md).

## Last digits

- **Transcendental functions** are rounded correctly for most arguments, and the calculator's own are not always. Some last digits therefore differ:

  | Function | Emulator | HP-15C firmware |
  |---|---|---|
  | e^3.908422867 (also check 100) | 49.82031672 | 49.82031671 |
  | cos 1000.5 in RAD | 9.710690144E−1 | 9.710690151E−1 |
  | cos 1.01E−5 in RAD | 9.999999999E−1 | 1 |
  | cos 1.570796327 in RAD | −2.051033808E−10 | −2.05E−10 |
  | tan 1.570796326 in RAD | 1.258025227E9 | 1.257861635E9 |

- **An exact tie in a function computed in `f64`** can round the wrong way: 5 ENTER 15 yˣ gives 3.051757812E10 instead of 3.051757813E10 ([issue 52](https://github.com/Aklo09/hp15c/issues/52)).
- **RAD trigonometry from 10⁸ up** uses plain `f64`, so the last digits can be wrong.
- **∫** agrees with the firmware digit for digit in about 98.5% of random integrals, and in all sixteen measured ones (check 113). In the rest the last digits differ, or it stops one iteration earlier or later.
- **SOLVE** searches exactly as the firmware does when the function values are the same. A function that uses one of the results above can lead it along another path.

## Matrices

- **A 1×1 matrix that holds 0:** its inverse is Error 0 in the firmware. Here the zero pivot is replaced as in larger matrices, so the inverse overflows to 9.999999999E99. MATRIX 9 gives `0.0000` in the firmware and `1.0000  -99` here.
- **1/x of an LU form with a 0 on its diagonal** is Error 0 in both. When the matrix is also the result matrix, the firmware leaves it partly changed, and the emulator leaves it as it was.
- **A negative row or column,** such as −1 in R0: the emulator and the firmware use its absolute value, but a real calculator showed `Error 3` once (check 52). It has not been checked again.

## Limits

- **∫ stops after 65,535 samples.** The firmware goes on beyond 262,143, and its own limit is not known.
- **SOLVE stops after 100,000 calls.** No limit was found in the firmware.
- **SOLVE next to a pole after an error:** one run on a real calculator went on where the firmware and the emulator stop with `Error 0` (check 28).

## Not modeled

- Switching the calculator off. ON clears an error or the blinking, and swapping the digit separators is a method and a button.
- Scrolling through a program by holding SST or BST in P/R mode.
- The speed of the calculator.

## Not checked

[decisions.md](decisions.md) marks single rules as *unverified*. Two larger questions are also open:

- **The annuity program** (Advanced Functions Handbook, pp. 26–28) with i = 0. The Handbook says Error 0, or Error 4 for PMT. By its own listing the program first jumps to a missing label, so the emulator gives Error 4 for every variable.
- **Two constants of SOLVE's search** rest on little data: the limit at which a secant counts as flat, and the treatment of a ratio between −0.001 and 0. `math/solve.rs` describes both.
