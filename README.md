# Pinyin Completion for OpenIDEA

输入拼音首字母或全拼，补全当前文档里的中文标识符。适用于所有语言，离线运行，不要求网络、外部进程、剪贴板或项目读写权限。

从 [Releases](https://github.com/shamork/openidea-pinyin-completion/releases/latest) 下载 `.oiplugin`，在 OpenIDEA 的「设置 → 插件 → 齿轮 → 从插件包文件安装」中选择它。需要插件 API `^1.23`。

在同一文件中先写 `decimal 订单金额 = 100m;`，再输入 `var total = ddje`，按 `Ctrl+Space`，选中「订单金额」。输入 `dingdan` 或 `dingdanjine` 也能匹配。补全保留原名及大小写，例如 `cxid` 匹配 `查询ID`。

插件按词扫描当前文档而非项目符号表，因此注释里的词也可能出现。每次最多返回 100 条，读音按单字匹配，不做多音词语境判断。

## 从源码构建

安装支持 Edition 2024 的稳定版 Rust 和 [OpenIDEA 插件 CLI](https://github.com/l0ng-ai/openidea/releases/tag/v0.1.60)，在本目录运行：

```sh
rustup target add wasm32-wasip2
cargo test --locked
cargo build --release --locked --target wasm32-wasip2
mkdir -p dist
cp "${CARGO_TARGET_DIR:-target}/wasm32-wasip2/release/pinyin_completion.wasm" dist/plugin.wasm
openidea-plugin pack . --out dist/pinyin-completion-local.zip
openidea-plugin check dist/pinyin-completion-local.zip
```

本项目采用 [MIT 许可](LICENSE)。拼音转换使用 [rust-pinyin](https://github.com/mozillazg/rust-pinyin)，字音数据来自 [pinyin-data](https://github.com/mozillazg/pinyin-data)。
