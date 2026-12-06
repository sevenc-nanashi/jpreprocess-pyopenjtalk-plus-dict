use std::{
    env,
    error::Error,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    time::Duration,
};

use flate2::read::GzDecoder;
use jpreprocess_core::pronunciation::Pronunciation;
use jpreprocess_dictionary::dictionary::to_dict::JPreprocessDictionaryBuilder;
use ring::digest::{digest, SHA256};

const REVISION: &str = "674ba8fb7e27e9eca0ef649ff59f2394bb691ce5";
const SOURCE_ARCHIVE_ENV: &str = "PYOPENJTALK_PLUS_SOURCE_ARCHIVE";
const PREBUILT_URL: &str = concat!(
    "https://huggingface.co/sevenc-nanashi/jpreprocess-pyopenjtalk-plus-dict/resolve/",
    "7641615f3fc7204d0720237954ad5dd2ad93471d/dicts/v1/dictionary.tar.gz",
);
const PREBUILT_SHA256: [u8; 32] = [
    0xcc, 0x0a, 0x91, 0x20, 0x96, 0x9e, 0x99, 0x32, 0xcb, 0xd6, 0x7c, 0x4e, 0x08, 0xd3, 0x32, 0x72,
    0x72, 0xc5, 0x8b, 0x50, 0xc3, 0x55, 0x1f, 0x51, 0x60, 0x3e, 0xc7, 0x37, 0x6c, 0x79, 0xe9, 0xc3,
];
const SOURCE_FILES: &[&str] = &[
    "char.def",
    "matrix.def",
    "unk.def",
    "fillers.csv",
    "heteronyms.csv",
    "naist-jdic.csv",
    "rare_syllables.csv",
    "symbols.csv",
    "unidic-csj.csv",
];

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-env-changed={SOURCE_ARCHIVE_ENV}");
    println!("cargo:rerun-if-changed=build.rs");

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo must set OUT_DIR"));
    let dictionary_dir = out_dir.join("dictionary");
    let reader: Box<dyn Read> = if let Some(path) = env::var_os(SOURCE_ARCHIVE_ENV) {
        let path = PathBuf::from(path);
        println!("cargo:rerun-if-changed={}", path.display());
        Box::new(File::open(path)?)
    } else {
        match download_prebuilt(&dictionary_dir) {
            Ok(()) => return Ok(()),
            Err(err) => println!(
                "cargo:warning=Could not use the prebuilt dictionary; building from source: {err}"
            ),
        }

        let url =
            format!("https://codeload.github.com/tsukumijima/pyopenjtalk-plus/tar.gz/{REVISION}");
        let agent: ureq::Agent = ureq::config::Config::builder()
            .timeout_global(Some(Duration::from_secs(180)))
            .build()
            .into();
        Box::new(agent.get(url).call()?.into_body().into_reader())
    };

    let source_dir = out_dir.join("source");
    fs::create_dir_all(&source_dir)?;
    let mut remaining = SOURCE_FILES.to_vec();
    let dictionary_path = Path::new("pyopenjtalk/dictionary");
    let mut archive = tar::Archive::new(GzDecoder::new(reader));
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?;
        let mut components = path.components();
        components.next();
        let Ok(relative_path) = components.as_path().strip_prefix(dictionary_path) else {
            continue;
        };
        let Some(index) = remaining
            .iter()
            .position(|name| relative_path == Path::new(name))
        else {
            continue;
        };
        let file = remaining.swap_remove(index);
        if !entry.header().entry_type().is_file() {
            return Err(format!("Expected a regular file in the source archive: {file}").into());
        }
        let mut output = File::create(source_dir.join(file))?;
        if file.ends_with(".csv") {
            normalize_csv(entry, output).map_err(|err| format!("{file}: {err}"))?;
        } else {
            io::copy(&mut entry, &mut output)?;
        }
    }
    if !remaining.is_empty() {
        return Err(format!("Missing dictionary source files: {}", remaining.join(", ")).into());
    }

    let mut metadata = JPreprocessDictionaryBuilder::default_metadata();
    metadata.name = "pyopenjtalk-plus".into();
    metadata.default_left_context_id = 1345;
    metadata.default_right_context_id = 1345;
    JPreprocessDictionaryBuilder::new(metadata).build_dictionary(&source_dir, &dictionary_dir)?;
    fs::remove_dir_all(source_dir)?;
    Ok(())
}

fn download_prebuilt(dictionary_dir: &Path) -> Result<(), Box<dyn Error>> {
    let archive = ureq::get(PREBUILT_URL)
        .config()
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .call()?
        .body_mut()
        .with_config()
        .limit(32 * 1024 * 1024)
        .read_to_vec()?;
    if digest(&SHA256, &archive).as_ref() != PREBUILT_SHA256 {
        return Err("SHA-256 mismatch for the prebuilt dictionary".into());
    }
    tar::Archive::new(GzDecoder::new(archive.as_slice())).unpack(dictionary_dir)?;
    Ok(())
}

fn normalize_csv(input: impl Read, output: File) -> Result<(), Box<dyn Error>> {
    const PRONUNCIATION: usize = 12;
    const ACCENT_AND_MORA_COUNT: usize = 13;

    let mut input = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(input);
    let mut output = csv::Writer::from_writer(output);
    for row in input.records() {
        let row = row?;
        let pronunciation = row
            .get(PRONUNCIATION)
            .ok_or("Missing pronunciation column")?;
        let accent = row
            .get(ACCENT_AND_MORA_COUNT)
            .ok_or("Missing accent column")?;

        // The two engines count certain morae differently, e.g. クォ is two in jpreprocess.
        let mut accents: Vec<_> = accent.trim().split(':').map(str::to_owned).collect();
        let pronunciations: Vec<_> = pronunciation.trim().split(':').collect();
        if accents.len() != pronunciations.len() {
            return Err(
                format!("Different numbers of pronunciation and accent segments: {row:?}").into(),
            );
        }
        for (pronunciation, segment) in pronunciations.into_iter().zip(&mut accents) {
            if let Some((accent, count)) = segment.split_once('/') {
                if count != "*" && !count.is_empty() {
                    let mora_count =
                        Pronunciation::parse(pronunciation, accent.parse()?)?.mora_size();
                    if count.parse::<usize>()? != mora_count {
                        *segment = format!("{accent}/{mora_count}");
                    }
                }
            }
        }
        let normalized_accent = accents.join(":");
        output.write_record(row.iter().enumerate().map(|(column, value)| {
            if column == ACCENT_AND_MORA_COUNT {
                &normalized_accent
            } else {
                value
            }
        }))?;
    }
    output.flush()?;
    Ok(())
}
