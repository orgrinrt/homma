//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A corpus's index, built where a search looks for it.

use std::num::NonZeroUsize;
use std::path::Path;

use muisti::repo::Words;
use muisti::{Corpus, Embedder, Header, Store};

/// Build the index of `corpus` where a search looks for the one of the corpus in `dir`.
pub fn index(dir: &Path, corpus: &Corpus) {
    let mut words = Words;
    let dimension = NonZeroUsize::new(words.dimension()).unwrap();
    let file = dir.join(".muisti/index.sqlite");
    let mut store = Store::open(&file, Header::new(words.model(), dimension)).unwrap();
    muisti::index(&mut store, corpus, &mut words, |_| {}).unwrap();
}
