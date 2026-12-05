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

## オフラインでビルドする

辞書の取得先は pyopenjtalk-plus のコミット `674ba8fb7e27e9eca0ef649ff59f2394bb691ce5` に固定しています。
GitHub からの取得を省くには、同コミットのソースアーカイブの絶対パスを `PYOPENJTALK_PLUS_SOURCE_ARCHIVE` に指定してください。

```sh
git -C /path/to/pyopenjtalk-plus archive --format=tar.gz --prefix=pyopenjtalk-plus/ \
  -o "$PWD/pyopenjtalk-plus.tar.gz" 674ba8fb7e27e9eca0ef649ff59f2394bb691ce5 pyopenjtalk/dictionary

PYOPENJTALK_PLUS_SOURCE_ARCHIVE="$PWD/pyopenjtalk-plus.tar.gz" cargo build --offline
```

辞書データのライセンスは [DICTIONARY-LICENSE.txt](DICTIONARY-LICENSE.txt) を参照してください。

## ライセンス

MIT Licenseで提供されています。
