# LiteParse 无 OCR 路径与 PDFium 的闭源商用条件

[研究问题 #3](https://github.com/dylaaan-booob/LitePage/issues/3) · macOS arm64 · 2026-12-17

**选型判断**　下述固定版本中，未发现要求公开 LitePage 源码或禁止修改后商业分发的条款。许可本身没有迫使项目缩小到只用 PDFium 或另换引擎。直接复用完整 Rust 库会扩大依赖核查范围。单独复用解析代码仍须履行其许可，随产品交付 PDFium 时还须单独处理原生库及其第三方声明。结论限于选型，不代表已审计最终产品或取得全部专利许可。

## Rust 代码和依赖

[固定工作区](https://github.com/run-llama/liteparse/blob/b889fb54bcef7b7a98f5aa341d6020ae35780d77/Cargo.toml)的 [liteparse 2.25.0](https://github.com/run-llama/liteparse/blob/b889fb54bcef7b7a98f5aa341d6020ae35780d77/crates/liteparse/Cargo.toml)、[liteparse-pdfium](https://github.com/run-llama/liteparse/blob/b889fb54bcef7b7a98f5aa341d6020ae35780d77/crates/pdfium/Cargo.toml) 和 [liteparse-pdfium-sys](https://github.com/run-llama/liteparse/blob/b889fb54bcef7b7a98f5aa341d6020ae35780d77/crates/pdfium-sys/Cargo.toml)（后两者均为 1.18.0）继承 Apache-2.0。按[仓库许可](https://github.com/run-llama/liteparse/blob/b889fb54bcef7b7a98f5aa341d6020ae35780d77/LICENSE)和 [Apache 第 2–4、6 条](https://www.apache.org/licenses/LICENSE-2.0)，可分发修改后的目标代码。向接收者提供许可副本，在修改文件中显著标明改动，随附源码时保留相关权利和归属声明。上游若附 NOTICE，须按第 4 条保留适用署名。本次源码根目录未见 NOTICE。贡献者专利授权有范围和诉讼终止条件，商标使用另有限制。

在 aarch64-apple-darwin 上用 Cargo 1.100.1 检查[锁文件](https://github.com/run-llama/liteparse/blob/b889fb54bcef7b7a98f5aa341d6020ae35780d77/Cargo.lock)。原锁与清单有六处工作区版本不符，复核用锁仅将四个 2.23.3 同步为 2.25.0、两个 1.17.0 同步为 1.18.0，第三方版本和校验值未变。复核命令如下，按包和版本去重，包含根包。

```sh
for edges in normal,no-proc-macro normal normal,build; do
  cargo tree --locked -p liteparse --no-default-features -e "$edges" \
    --prefix none --format '{p}|{l}' | sed 's/ (\*)$//' | sort -u
done
```

- 排除过程宏的普通依赖图有 237 项，含过程宏时有 262 项。两者的差额来自过程宏及其依赖。加入构建依赖后共有 282 项。检查这些包的许可字段，未见空项、强制开源或限非商用声明。以上是[依赖图](https://doc.rust-lang.org/cargo/commands/cargo-tree.html)，无法直接计作交付组件数。
- 默认特性关闭后图中没有 tesseract-rs、ort、tract-onnx 或 oar-ocr。本范围也不附模型、不调用 OCR 服务。[运行配置](https://github.com/run-llama/liteparse/blob/b889fb54bcef7b7a98f5aa341d6020ae35780d77/crates/liteparse/src/config.rs)仍支持远程 OCR，应保持关闭。普通依赖仍有 image 0.25.10、rav1e 0.8.1、lopdf 0.42.0，以及 reqwest 0.13.4 经 rustls 到 aws-lc-sys 0.46.0 的链。若相应代码进入产品，按各包原文保留适用版权、许可及免责文本。特别是 [AWS-LC](https://docs.rs/crate/aws-lc-sys/0.46.0/source/LICENSE)、[encoding_rs](https://docs.rs/crate/encoding_rs/0.8.35/source/Cargo.toml) 和 [unicode-ident](https://docs.rs/crate/unicode-ident/1.0.24/source/Cargo.toml) 的 AND 条件须同时满足，只有 OR 分支可以择一。
- 仅加入构建边后出现的 20 项包含 tar、ureq、ring、webpki-roots、cc、cmake。仅在构建机运行这些工具不会自动使其成为随包分发项。生成代码、嵌入数据及编入产品的原生代码仍需单独识别。其他工作区绑定、开发依赖和 CLI 可执行文件不在交付假设内。

## PDFium 样包

[chromium/8193 发布页](https://github.com/run-llama/pdfium-binaries/releases/tag/chromium%2F8193)的 [pdfium-mac-arm64.tgz](https://github.com/run-llama/pdfium-binaries/releases/download/chromium/8193/pdfium-mac-arm64.tgz) 实测 SHA-256 为 `aa30b19e440283100ca716ed3f9cd920a2069e52de0dfbcfc614ab3f21df6ff8`，与 GitHub 资产摘要和 [build.rs](https://github.com/run-llama/liteparse/blob/b889fb54bcef7b7a98f5aa341d6020ae35780d77/crates/pdfium-sys/build.rs) 一致。下列文件名均相对该归档。VERSION 为 160.0.8193.0，args.gn 禁用 V8、XFA，启用 mimalloc。`otool -L lib/libpdfium.dylib` 除自身只列 Apple 系统依赖，无法枚举静态编入的组件。

| 样包原文 | 对二进制分发的影响 |
| --- | --- |
| 根 LICENSE、licenses/pdfium.txt | 根 MIT 文本针对打包项目。保留该文本，并完整附上 PDFium 文件中的 BSD 三条款与 Apache 文本。BSD 要求随附版权、条件和免责，不得未经许可借 Google 或贡献者名义背书。 |
| licenses/freetype.txt 第 2、3 节 | 样包给出 FreeType License。随附文档明确说明产品部分使用 FreeType 团队的工作成果，遵守宣传限制。提供主页链接属于建议。 |
| licenses/libjpeg_turbo.ijg 第 2 条、licenses/libjpeg_turbo.md | 产品文档加入 “This software is based in part on the work of the Independent JPEG Group.” 若包含或使用 TurboJPEG API，文档还需附 Modified BSD 原文。不得借相关名称宣传。 |
| licenses/icu.txt 第 464–527 行、licenses/llvm-libc.txt | ICU 的 GPL 段落针对 aclocal.m4 中的 pkg.m4 和 config.guess，附 Autoconf 例外，归档未携带这两个脚本。LLVM 文本提到 GPLv2 是组合例外。均不足以推断动态库整体受 GPL 约束。 |
| licenses/agg23.txt、licenses/libopenjpeg.txt | AGG 2.3 允许销售并要求保留版权。OpenJPEG 的 BSD 两条款明确未授予所提及的第三方及贡献者专利等权利。 |

**交付前仍需核对**　构建脚本可优先使用环境路径、vendor 或缓存，且复制动态库时不会连带复制声明。应确认最终实际加载的库来源及修改记录，随包保留根 LICENSE 和 licenses/ 全部 19 份文件，并在随附文档履行上述署名。再对照最终链接内容、内嵌资源和实际启用的特性补齐 Rust 及原生第三方声明。样包自带清单未独立证明覆盖全部内嵌内容。自行重编 PDFium、换平台或改用其他版本时，应依据对应产物重新判断。
