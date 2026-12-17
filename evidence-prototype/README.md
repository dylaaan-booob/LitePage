# LitePage 区域截图对照原型

判断普通文字何时需要随图保留。仅供决策，参数和匹配方式均为实验构造。使用与上轮相同的 LiteParse b889fb54 局部投影和 PDFium 8193 原页，结合 PDFium 对象及祖先矩形裁剪。在每个局部分区中沿实际空白拆块，用 model.js 选择表示并合并，按分区顺序直接输出。没有 OCR、模型、移图接句和兜底重排。

本地复看可双击 review.html。选择页和方法，点击右侧图文块在左侧定位。预览来自原页 JPEG，实际样本是 out 下每篇的 paper.md 和 img/*.png，选页按物理顺序拼接。group 合并至多三行，split 合并至多两行，prose 在 group 基础上保护有多行贴满栏宽的段落，objects 只看 Image 和较密集路径。所有变体均沿用局部分栏。仅图形对照会丢掉无文字也未命中图形的块，页面中会提示。

复跑需要本机既有研究缓存。将 base 链接到第二轮目录（本地提交 cb8bd28 的 region-prototype 生成的 extended、cache 和 prev/out），objects.jsonl 链接到 Form 调查的同名输出。每行是含 pdf、page、objs 的 JSON，每个对象含 kind、path、box 和 clips，坐标为左上原点的 pt，路径按层索引，未知裁剪忽略。使用 Node.js 和含 numpy、Pillow 的 Python 运行 python build.py。源 PDF、提取物、环境和含论文的 HTML 仅存本机，仓库代码不能单独重建输入。

样本均来自原 118 页回顾集，覆盖双栏、跨栏、上下排列的图组、共享题注、算法和推导。原论文按 arXiv ID 可定位到 [ResNet](https://arxiv.org/abs/1512.03385)、[Adam](https://arxiv.org/abs/1412.6980)、[GAN](https://arxiv.org/abs/1406.2661)、[Transformer](https://arxiv.org/abs/1706.03762)、[签名验证](https://arxiv.org/abs/1607.04573)和 [ViT](https://arxiv.org/abs/2010.11929)。仍主要是两端对齐的英文论文，未验证泛化能力。页面框覆盖检查不能证明文字内容无损。此原型未解决原生字符缺失、控制字符、行内上下标和 Markdown 转义。

选定对照为 prose。GAN 第 4 页保留算法框和包含 Note that 的推导，ViT 第 3 页保留 Similar to BERT 段落文字。两、三行不是规格。详见[普通文字默认保留时，哪些版面证据足以改用区域截图？](https://github.com/dylaaan-booob/LitePage/issues/2)。
