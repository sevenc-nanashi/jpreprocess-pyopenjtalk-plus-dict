# jpreprocess-pyopenjtalk-plus-dict

[pyopenjtalk-plus のシステム辞書](https://github.com/tsukumijima/pyopenjtalk-plus/tree/674ba8fb7e27e9eca0ef649ff59f2394bb691ce5/pyopenjtalk/dictionary)を jpreprocess 0.17 で使うためクレート。

[jpreprocess-naist-jdic](https://github.com/jpreprocess/jpreprocess/blob/main/crates/jpreprocess-naist-jdic/README.md) に相当するものです。

## 使い方

```rust
use jpreprocess::JPreprocess;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dictionary = jpreprocess_pyopenjtalk_plus_dict::load()?;
    let jpreprocess = JPreprocess::with_dictionaries(dictionary, None);

    for label in jpreprocess.extract_fullcontext("毎日体を動かす。")? {
        println!("{label}");
    }
    Ok(())
}
```

## ビルド時の辞書取得

通常は Hugging Face の [`dicts/v1/dictionary.tar.gz`](https://huggingface.co/sevenc-nanashi/jpreprocess-pyopenjtalk-plus-dict/blob/main/dicts/v1/dictionary.tar.gz) を取得し、SHA-256 を確認してからクレートに組み込みます。取得・検証・展開に失敗した場合は、GitHub から pyopenjtalk-plus の固定コミット `674ba8fb7e27e9eca0ef649ff59f2394bb691ce5` のソースを取得して辞書を生成します。

### オフラインでビルドする

`PYOPENJTALK_PLUS_SOURCE_ARCHIVE` に同コミットのソースアーカイブの絶対パスを指定すると、ダウンロードを行わず、そのアーカイブから辞書を生成します。

```sh
git -C /path/to/pyopenjtalk-plus archive --format=tar.gz --prefix=pyopenjtalk-plus/ \
  -o "$PWD/pyopenjtalk-plus.tar.gz" 674ba8fb7e27e9eca0ef649ff59f2394bb691ce5 pyopenjtalk/dictionary

PYOPENJTALK_PLUS_SOURCE_ARCHIVE="$PWD/pyopenjtalk-plus.tar.gz" cargo build --offline
```

辞書データのライセンスは [DICTIONARY-LICENSE.txt](DICTIONARY-LICENSE.txt) を参照してください。

## ライセンス

MIT Licenseで提供されています。
