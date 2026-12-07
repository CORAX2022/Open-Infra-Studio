# 中国版（cn-profile）

这个分支给 Open Infra Studio 加了一套 **CN 区域档案**，并让界面、图签、图例可以说中文。

## 它是什么

- **区域档案**：`Region::China`，与上游已有的 `NL` / `US` / `international` 并列。选它以后，插件按中国的习惯给默认值：坐标系用 CGCS2000，底图源用天地图，图签日期用 `yyyy-mm-dd`。
- **中文界面**：`Lang::Zh`。界面语言、命令提示、报错都能切中文，覆盖 96.8% 的 `tr("nl","en")` 词条，未收录的回落英文。

## 它不是什么

**图层标准**仍然是 NLCS，没有换成《总图制图标准》。图层码（`B-XX-VH-…`）、线型、图例符号、图签里的 `NLCS 5.02` 都没动。原因是换图层体系会牵动 `nlcs_check` 校验、让图纸无法交回荷兰项目，是另一个量级的改动。

所以现在这个版本准确的叫法是「**中文界面 + 中国区域参数**」，不是「中国制图标准版」。

## 构建

需要 Rust + 一个 C 工具链。本仓库在 Windows 上用 gnu 目标验证过（没有 MSVC 也行）：

```powershell
rustup target add stable-x86_64-pc-windows-gnu
# 还需要 winlibs MinGW 在 PATH 里
cargo build --release -p open-infra
```

产物是 `target/release/open_infra.dll`，替换宿主插件目录里的
`openaec.open-infra-windows-x86_64.dll` 即可。

**版本绑定**：插件 API 是 33，只能配 Open CAD Studio **v2026.48**。宿主升到 v2026.49（插件 API 34–46）后本插件不加载——这是宿主的行为，不是这里改坏的。

`plugin.toml` 的 `version` 必须与 dll 导出一致，写成别的值（例如 `2026.49.0-cn.1`）宿主会直接跳过。

## 天地图 key

key 不进仓库。放在 `open-infra/settings.json` 的 `tianditu_key` 字段，或环境变量 `TIANDITU_KEY`。
没有 key 时天地图条目会提示「粘贴 key 启用」，不会伪装成可用。

## 验证

```powershell
cargo test -p open-infra --lib
cargo clippy -p open-infra --lib
```

和中文化相关的测试（改动它们等于改动承诺）：

| 测试 | 守住什么 |
|------|----------|
| `china_profile_is_selectable_and_scoped_to_cn` | CN 档案能被选中，国家码是 `CN` |
| `region_list_starts_with_china_and_keeps_four_profiles` | 区域列表有 4 项、CN 排第一 |
| `zh_strings_resolve_english_keys` | 词表按英文键命中 |
| `every_group_has_a_chinese_wording` | NLCS 32 个主组都有中文名，新增分组缺名会失败 |
| `the_bundled_faces_alone_have_no_chinese_glyphs` | 钉住「不装系统字体就出豆腐块」这个坑 |
| `china_presets_carry_the_tianditu_key_placeholder` | 6 条天地图源都在，且覆盖 vec/img/ter/cta/cva/cia |

## 已知问题

- **字体**：中文靠系统字体（`Deng.ttf` / `msyh.ttc` / `simhei.ttf`），找不到就退回 egui 自带字体、中文显示成方框。这是有意的：不内嵌商用字体。
- **格式化消息**：`tr_fmt!` 需要为每个语言写一条字面量模板，目前只覆盖了导入/出图摘要等关键路径；其余仍显示英文。
- **代理**：插件的 HTTP 走 ureq，不读 `HTTP_PROXY`。系统代理只影响 curl 之类的工具，用 curl 验证天地图时要 `--noproxy '*'`，否则会拿到 CloudWAF 的 418。
