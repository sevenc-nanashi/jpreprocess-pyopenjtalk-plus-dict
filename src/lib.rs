//! The pyopenjtalk-plus system dictionary for jpreprocess.

use std::sync::Arc;

use lindera_dictionary::{
    dictionary::{
        character_definition::CharacterDefinition, connection_cost_matrix::ConnectionCostMatrix,
        metadata::Metadata, prefix_dictionary::PrefixDictionary,
        unknown_dictionary::UnknownDictionary, Dictionary,
    },
    LinderaResult,
};

macro_rules! dictionary_bytes {
    ($file:literal) => {
        &include_bytes!(concat!(env!("OUT_DIR"), "/dictionary/", $file))[..]
    };
}

/// Loads the bundled dictionary for use with `jpreprocess::JPreprocess::with_dictionaries`.
pub fn load() -> LinderaResult<Dictionary> {
    Ok(Dictionary {
        metadata: Arc::new(Metadata::load(dictionary_bytes!("metadata.json"))?),
        prefix_dictionary: Arc::new(PrefixDictionary::load(
            dictionary_bytes!("dict.trie"),
            dictionary_bytes!("dict.valsidx"),
            dictionary_bytes!("dict.vals"),
            dictionary_bytes!("dict.wordsidx"),
            dictionary_bytes!("dict.words"),
        )?),
        connection_cost_matrix: Arc::new(ConnectionCostMatrix::load(dictionary_bytes!(
            "matrix.mtx"
        ))?),
        character_definition: Arc::new(CharacterDefinition::load(dictionary_bytes!(
            "char_def.bin"
        ))?),
        unknown_dictionary: Arc::new(UnknownDictionary::load(dictionary_bytes!("unk.bin"))?),
    })
}
