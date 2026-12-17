# LitePage

使用 Rust 工具链在本地转换整篇 PDF。首次构建需要下载依赖和配套的 PDFium 动态库。

```sh
cargo run --release --locked -- paper.pdf output
```

每篇论文使用独立的输出目录。按 `output/paper.md` 的顺序读取正文和相对引用的 `images/*.png`。再次使用同一目录会覆盖同名文件，旧图片可能留在目录里。

## 验收

```sh
cargo test --locked
ADAM_PDF=/path/to/1412.6980.pdf \
GAN_PDF=/path/to/1406.2661.pdf \
RESNET_PDF=/path/to/1512.03385.pdf \
TRANSFORMER_PDF=/path/to/1706.03762.pdf \
SIGNATURE_PDF=/path/to/1607.04573.pdf \
VIT_PDF=/path/to/2010.11929.pdf \
cargo test --locked -- --include-ignored
```

两页自制 PDF 用不同颜色的象限标明方向，在位图上叠放原生文字。测试从转换后的 Markdown 检查标题、正文、图文顺序、页序和重复，解码引用图片核对颜色与文字墨迹。无框表格样例用不同颜色检查同一张截图中各行的先后关系。

另有自制样例检查无对应文字的细折线、超出公式文字范围的标记、图形和推导部分重叠时的内容归属。密集图版样例检查前后页顺序、上下两图和图内标签。页脚写作 `2` 或 `Page 2` 时均省略，图片化页脚可以另成小图，主图范围和顺序保持一致。未确认的 `2024`、跨页残句、短标题和脚注仍在原位输出。

第二条命令另用六篇本地论文做整篇转换，重点检查以下页面。

- [ResNet](https://arxiv.org/abs/1512.03385) 第 4–5 页的跨栏图、双栏顺序和脚注。
- [Adam](https://arxiv.org/abs/1412.6980) 第 5–7 页的分式、插图和邻近正文。
- [Transformer](https://arxiv.org/abs/1706.03762) 第 4、8、9 页的共用题注和表格。
- [GAN](https://arxiv.org/abs/1406.2661) 第 4–5 页的算法框、公式和推导。
- [签名验证](https://arxiv.org/abs/1607.04573) 第 2、6 页的罗马数字表题及正文引用。
- [ViT](https://arxiv.org/abs/2010.11929) 第 3 页含上下标的连续正文。

视觉验收时将原页和按引用展开图片的 Markdown 并排，检查截图边界、图内标注及邻近正文。

## 上游与署名

选型时的许可调查、适用版本和分发前检查项见 [LiteParse 与 PDFium 闭源商用研究](docs/research/liteparse-pdfium.md)。

LitePage 使用 LlamaIndex 的 [LiteParse](https://github.com/run-llama/liteparse/tree/b889fb54bcef7b7a98f5aa341d6020ae35780d77) 2.25.0 和同仓库的 PDFium Rust 绑定 1.18.0。[固定 fork 提交](https://github.com/dylaaan-booob/liteparse/commit/a7886db54f53b8c28e800ae9efac44e5eb047d0d) 只修改 `tex_math::emitted`，不再输出 TeX 替换项，也不消耗原始字符。上游候选计算仍保留。见 [Apache License 2.0](licenses/LiteParse.txt)。

构建关闭 LiteParse 默认特性。转换只使用本地打开、原生提取、组行和 PDFium 对象及渲染接口，不进入 OCR 或模型阶段。

PDFium 采用 [run-llama/pdfium-binaries chromium/8193](https://github.com/run-llama/pdfium-binaries/releases/tag/chromium%2F8193)。[许可及第三方声明](licenses/pdfium/) 原样取自 pdfium-mac-arm64.tgz，SHA-256 为 `aa30b19e440283100ca716ed3f9cd920a2069e52de0dfbcfc614ab3f21df6ff8`。发行时需根据实际平台、依赖和交付文件复核。

完整论文集的复现步骤、首次结果、视觉检查及耗时见[整篇论文验收](docs/acceptance.md)。
