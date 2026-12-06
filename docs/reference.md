# Reference manuals

The emulator's behavior is checked against two HP manuals, and two HP Journal articles explain how SOLVE and ∫ work. They are HP's copyrighted works, so they are not in the repository: keep your own copies in `docs/reference/`, which git ignores.

| File in `docs/reference/` | Manual | HP part number | Edition | Pages |
|---|---|---|---|---|
| `HP-15C Owner’s Handbook.pdf` | HP-15C Owner's Handbook | 00015-90001 | 2.4, Sep 2011 | 288 |
| `HP-15C ADVANCED FUNCTIONS HANDBOOK.pdf` | HP-15C Advanced Functions Handbook | 00015-90011 | © 1982, 2012 | 186 |

Both articles are by William M. Kahan and describe the HP-34C, whose SOLVE and ∫ the HP-15C shares. Keep each whole issue; their PDF page numbers are the printed ones. The scans' text layer has most spaces missing, so read the pages as images.

| File in `docs/reference/` | Article | Pages | What it adds to the Handbooks |
|---|---|---|---|
| `HP Journal 1979-12.pdf` | "Personal Calculator Has Key to Solve Any Equation f(x) = 0", *Hewlett-Packard Journal*, December 1979 | 20–26 | How SOLVE chooses its next guess, when it reports a root, and when it gives up (p. 21 onward) |
| `HP Journal 1980-08.pdf` | "Handheld Calculator Evaluates Integrals", *Hewlett-Packard Journal*, August 1980 | 23–31 | The sample counts, the stopping rule and how the uncertainty is computed (p. 26) |

Copies of the issues are at <https://www.hparchive.com/Journals/HPJ-1979-12.pdf> and <https://www.hparchive.com/Journals/HPJ-1980-08.pdf>.

The Museum of HP Calculators (<https://www.hpmuseum.org>) distributes HP's calculator manuals with HP's permission. The build and tests do not read these files, so the names above only matter to people and agents looking things up.

## Reading them with Claude Code

The `Read` tool renders PDF pages with poppler. Install it with `brew install poppler`; without it, the PDFs cannot be read. Poppler also provides `pdftotext`, which is quicker for searching: `pdftotext -f 27 -l 27 <file> -` prints PDF page 27, which is not the same as printed page 27.

## Citing them

- Cite the manual and its printed page number, for example "Owner's Handbook, p. 27". PDF page numbers differ between scans.
- Keep quotations to a sentence or two. Do not copy tables or worked examples into the repository: write the expected values as tests, with the citation in a comment.
