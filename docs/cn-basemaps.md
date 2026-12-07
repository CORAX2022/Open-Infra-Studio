# 中国底图与在线服务清单

> 适用版本：Open Infra Studio `cn-profile`（插件 API 33 / 宿主 Open CAD Studio 2026.48）
> 更新日期：2026-12-07　实测环境：中国大陆网络，Clash 规则模式（国内直连）

这份清单回答一个问题：**中国用户点开「服务目录」时，应该看到哪些底图；哪些能内置，哪些必须由用户自己加。**

---

## 1. 收录原则

内置服务必须同时满足三条，缺一不进 `assets/servers/world.json`：

1. **公开可授权**：不需要商务合同、不需要企业账号就能合法取瓦片。需要企业协议的一律不内置。
2. **可自动隐藏**：需要密钥的服务用 `{tk}` 占位符，没配密钥时整条不展示，避免用户点开就是一个 401 的坏图层。
3. **可实测**：写入时填 `verified` 日期，并能在本项目声明的坐标系下落位。

---

## 2. 已内置：天地图（6 条，需自备密钥）

来源：国家地理信息公共服务平台 <https://www.tianditu.gov.cn/>，署名「© 天地图」。

| id | 图层参数 | 用途 | category |
|----|----------|------|----------|
| `w-cn-tianditu-vec` | `vec_w` | 矢量底图（路网、水系、居民地） | basemap |
| `w-cn-tianditu-cva` | `cva_w` | 矢量注记（地名、境界注记） | basemap |
| `w-cn-tianditu-img` | `img_w` | 影像底图 | aerial |
| `w-cn-tianditu-cia` | `cia_w` | 影像注记 | aerial |
| `w-cn-tianditu-ter` | `ter_w` | 地形晕渲 | elevation |
| `w-cn-tianditu-cta` | `cta_w` | 地形注记（高程、等高线注记） | elevation |

**瓦片模板**（`{s}` 为子域、`{tk}` 为密钥）：

```
https://t{s}.tianditu.gov.cn/DataServer?T=vec_w&x={x}&y={y}&l={z}&tk={tk}
```

- `{s}` 由插件按请求序号轮询 t0–t7（`raster::subdomain()`），一屏内会用到全部 8 个镜像。
- 数据为 **Web 墨卡托（EPSG:3857）** 瓦片，可与其它 3857 底图直接叠加。

**密钥配置**（二选一，密钥不进 git）：

- 环境变量 `TIANDITU_KEY`
- `open-infra/settings.json` 里写 `"tianditu_key": "<你的 tk>"`

申请：天地图控制台 → 创建应用 → 取得「浏览器端」密钥。个人开发者有免费额度。

---

## 3. 不内置：需用户自行添加

这些服务技术上能取瓦片，但**许可或坐标系**不适合内置，列出来是为了让用户知道“为什么没有”。

| 服务 | 瓦片模板 | 坐标系 | 为什么不内置 |
|------|----------|--------|--------------|
| 高德 矢量 | `https://webrd0{1-4}.is.autonavi.com/appmaptile?lang=zh_cn&size=1&scale=1&style=8&x={x}&y={y}&z={z}` | **GCJ-02** | 服务条款禁止未授权转用；且 GCJ-02 与 CGCS2000 存在 100–700 m 偏移 |
| 高德 影像 | `https://webst0{1-4}.is.autonavi.com/appmaptile?style=6&x={x}&y={y}&z={z}` | GCJ-02 | 同上 |
| 腾讯 卫星 | `https://p0.map.gtimg.com/sateTiles/{z}/{x>>4}/{y>>4}/{x}_{y}.jpg`（按 16×16 分块） | GCJ-02 | 同上；瓦片编号规则与标准 XYZ 不同，需插件支持分块路径 |
| 百度 | — | **BD-09** | 投影与编号规则都不同，且条款更严；不建议 |
| Esri World Imagery | `https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}` | EPSG:3857 | Esri 条款只允许在 ArcGIS 生态内免费叠加，第三方应用需另行授权 |
| OSM | 已有 `w-global-*` 条目 | EPSG:3857 | 不需要再加；中文注记来自 OSM 数据本身 |

### 自行添加的两种方式

**方式一（推荐）QGIS 导入**：QGIS 里把 XYZ 连接填好 → 导出 XML → 插件「服务 → 从 QGIS 导入」。插件自 P1.5 起放行 `{s}` 占位符，带子域的连接也能导入。

**方式二 直接写用户服务文件** `open-infra/servers.json`（与 `settings.json` 同目录），结构同 `MapServer`：

```json
[
  {
    "id": "user-amap-vec",
    "kind": "xyz",
    "name": "高德矢量（GCJ-02，仅作参考底图）",
    "region": "China",
    "url": "https://webrd01.is.autonavi.com/appmaptile?lang=zh_cn&size=1&scale=1&style=8&x={x}&y={y}&z={z}",
    "attribution": "© 高德地图",
    "default_layer": "",
    "max_zoom": 18
  }
]
```

> `kind` 取值 `xyz` / `wms` / `wfs`；`min_zoom` 可省略；`builtin` 字段由程序填，不要写。

---

## 4. 坐标系这件事必须说清楚

| 底图 | 实际坐标系 | 与项目坐标系（CGCS2000 高斯-克吕格）的关系 |
|------|------------|--------------------------------------------|
| 天地图 | Web 墨卡托（EPSG:3857），基准 CGCS2000 | 投影不同，**同一位置可对上**；量算需在项目坐标系里做 |
| OSM / Esri | WGS84 → Web 墨卡托 | 与 CGCS2000 差异在厘米级，实务可忽略 |
| 高德 / 腾讯 | GCJ-02（加偏后的“火星坐标”） | **有 100–700 m 系统性偏移**，只能看不能量 |
| 百度 | BD-09（GCJ-02 再偏移一层） | 偏移更大，不建议用于规划图 |

因此插件的定位是：**底图只用于定位参考，面积与长度一律在项目坐标系的矢量对象上量算**，不要拿底图量距离。

---

## 5. 实测记录（2026-12-07）

请求：z12 / x=3372 / y=1551（北京城区），`curl` 经规则模式代理（国内域名直连）。

| 服务 | HTTP | 类型 | 大小 | 备注 |
|------|------|------|------|------|
| 天地图 `vec_w` | 200 | PNG | 27,448 B | |
| 天地图 `img_w` | 200 | JPG | 18,691 B | |
| 天地图 `ter_w` | 200 | JPG | 5,372 B | |
| 天地图 `cta_w` | 200 | PNG | 13,645 B | 本次新增 |
| 天地图 `cva_w` | 200 | PNG | 4,598 B | |
| 天地图 `cia_w` | 200 | PNG | 16,330 B | |
| 天地图 `eva_w`（境界） | **418** | HTML | — | CloudWAF 拦截；境界已含在 `vec_w`/`cva_w` 里，不单独收录 |
| Esri World Imagery | 200 | JPEG | 20,531 B | 未内置（见 §3） |
| 高德 `webrd` | 200 | PNG | 20,172 B | 未内置（见 §3） |
| 腾讯 卫星 | 200 | JPEG | 671 B | 未内置（见 §3） |

---

## 6. 自查命令

怀疑底图取不到时，先分辨是“网络出口”还是“密钥/URL”的问题：

```bash
# 期望：HTTP 200 且前 4 字节是 89 50 4E 47（PNG）
curl -sS -o t.png -w "%{http_code} %{content_type} %{size_download}\n" \
  "https://t0.tianditu.gov.cn/DataServer?T=vec_w&x=3372&y=1551&l=12&tk=<你的 tk>"
```

- 返回 PNG → 服务与密钥正常。
- 返回 HTML「访问被拦截！」并带 418 → CloudWAF 按出口 IP 拦截。**注意本插件自己不走系统代理**（`ureq` 无代理配置），所以插件的取瓦片路径与你 curl 的路径可能不同；用 curl 复现不到时，先确认 curl 是否被 `HTTP_PROXY` 带到了境外出口。

---

## 7. 未做与后续

- **全国地理信息资源目录服务系统**（webmap.cn）：没有公开的 XYZ/WMTS 接口，暂不内置。
- **天地图 `_c` 变体**（经纬度瓦片）：与 `_w` 混用会错位，不收录；需要时用户自行添加。
- **行政区划矢量**（省界/县界/村界）：天地图只提供栅格注记，矢量需另找来源（民政部区划代码 + OSM 边界），属 P2 之后。
- 图签/图例按中国制图习惯（GB/T 20257 图式）：**待用户提供样例后开工**，需要样例图 + 期望的图幅尺寸。
