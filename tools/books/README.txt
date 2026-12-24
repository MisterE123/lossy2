How assets/books was made: get.py fetches the texts from GITenberg; cleaner.rs (with src/books/clean.rs) turns them into marked lines, cut at the places in cuts.txt; pack.rs packs them; fonts.py makes the faces from Google Fonts' Old Standard, EB Garamond and IM Fell.
A change to assets/books/works.txt must be followed by tools/library_text.py: the titles on the backs are taken from it.
