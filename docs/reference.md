# Reference manuals

The emulator's behavior is checked against two HP manuals. They are HP's copyrighted works, so they are not in the repository: keep your own copies in `docs/reference/`, which git ignores.

| File in `docs/reference/` | Manual | HP part number | Edition | Pages |
|---|---|---|---|---|
| `HP-15C Owner’s Handbook.pdf` | HP-15C Owner's Handbook | 00015-90001 | 2.4, Sep 2011 | 288 |
| `HP-15C ADVANCED FUNCTIONS HANDBOOK.pdf` | HP-15C Advanced Functions Handbook | 00015-90011 | © 1982, 2012 | 186 |

The Museum of HP Calculators (<https://www.hpmuseum.org>) distributes HP's calculator manuals with HP's permission. The build and tests do not read these files, so the names above only matter to people and agents looking things up.

## Reading them with Claude Code

The `Read` tool renders PDF pages with poppler. Install it with `brew install poppler`; without it, the PDFs cannot be read. Poppler also provides `pdftotext`, which is quicker for searching: `pdftotext -f 27 -l 27 <file> -` prints PDF page 27, which is not the same as printed page 27.

## Citing them

- Cite the manual and its printed page number, for example "Owner's Handbook, p. 27". PDF page numbers differ between scans.
- Keep quotations to a sentence or two. Do not copy tables or worked examples into the repository: write the expected values as tests, with the citation in a comment.
