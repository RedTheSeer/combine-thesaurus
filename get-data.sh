#!/bin/bash
# Fetches what prep.py needs (about 1.2 GB, only if you want to rebuild data/words.bin). Also: pip install nltk wordfreq numpy
set -e; mkdir -p "$(dirname "$0")/data/raw/nltk/corpora"; cd "$(dirname "$0")/data/raw"
R=https://raw.githubusercontent.com
for u in $R/open-dict-data/ipa-dict/master/data/en_UK.txt $R/JoseLlarena/Britfone/master/britfone.main.3.0.1.csv \
  $R/nltk/nltk_data/gh-pages/packages/corpora/{gutenberg,wordnet31}.zip \
  $R/hyperreality/American-British-English-Translator/master/data/american_spellings.json; do curl -fLO "$u"; done
unzip -qo gutenberg.zip -d nltk/corpora; unzip -qo wordnet31.zip -d nltk/corpora
curl -fL https://github.com/RaRe-Technologies/gensim-data/releases/download/conceptnet-numberbatch-17-06-300/conceptnet-numberbatch-17-06-300.gz | zcat | grep -a '^/c/en/' | sed 's#^/c/en/##' > nb_en.txt
