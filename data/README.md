# About words.bin

`words.bin` is the dictionary the app carries. It is shared under **[Creative Commons Attribution-ShareAlike 4.0](https://creativecommons.org/licenses/by-sa/4.0/)** (full text in `licences/CC-BY-SA-4.0.txt`), not under the licence that covers the code. Two of its sources require that. It means you may use this one file for anything, including commercially, as long as you give credit and share your version the same way.

It is adapted from:

- **ConceptNet Numberbatch 17.06**, by Luminoso Technologies, Inc., CC BY-SA 4.0. https://github.com/commonsense/conceptnet-numberbatch
  Changed: English words only, cut from 300 numbers per word to 128, and rounded. Also used to work out a position for each meaning of a word.
- **wordfreq**, by Robyn Speer, data CC BY-SA 4.0. https://github.com/rspeer/wordfreq (uses Google Books Ngrams, http://books.google.com/ngrams, among other sources)
  Changed: only the frequency of each listed word is kept.
- **WordNet 3.1**, © Princeton University. https://wordnet.princeton.edu
  Changed: spellings made British, some entries left out, author credits trimmed from definitions.
- **ipa-dict** (MIT), https://github.com/open-dict-data/ipa-dict, and **Britfone** (MIT), https://github.com/JoseLlarena/Britfone, for pronunciations.
- **American-British-English-Translator** (MIT), https://github.com/hyperreality/American-British-English-Translator, for spellings.
- Sentences from out-of-copyright novels in the **Project Gutenberg** selection that comes with NLTK.

The notices for each are in the `licences` folder.
