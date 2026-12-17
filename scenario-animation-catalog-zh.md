# GTA VI 场景动画目录（中文说明）

本文依据 VISE 菜单中的 [场景目录源码](../plugins/vise-menu/src/scenario_catalog.hpp)，概述游戏版本 **1.0.2.1** 的可调用 NPC 场景内容。目录包含 **742 个场景条目**，按用途分为 10 类；条目名称、显示名称和哈希来自场景注册表数据。

> **重要区别：**这里列的是可启动的 *scenario（场景）*，不是从动画文件中逐条提取的单个动作片段。一个场景可以依条件选择动画组、道具或姿势变化。目录里的名称是便于查找的标识，不保证就是游戏 UI 中显示的名称，也不单独证明每个场景适用于所有角色、地点或模型。

## 分类一览

| 分类 | 数量 | 内容概述 | 目录中的例子 |
|---|---:|---|---|
| 坐姿（Sitting） | 206 | 长椅、椅子、吧凳、沙发、地面、台阶和路沿上的坐姿，以及饮酒、吸烟、看手机、阅读、进食、打盹等状态。 | `sit_bench_cellphone`（长椅看手机）、`sit_chair_attable_read_book`（桌边椅子阅读）、`sit_sofa_middle_watchtv`（沙发看电视） |
| 站立与待机（Standing & Idle） | 164 | 普通待机、交谈/观察姿势、店员与警卫行为、手机和相机操作、跳舞、锻炼、清洁、园艺及工作动作。 | `stand_wait`（等待）、`stand_cellphone_camera_selfie`（手机自拍）、`stand_shopkeeper`（店员）、`stand_pee`（站立小便） |
| 倚靠（Leaning） | 75 | 倚靠酒吧、柜台、栏杆、墙面或立柱，并组合饮酒、吸烟、跳舞、看手机、醉酒等状态。 | `lean_wall_back_cellphone`（背靠墙看手机）、`lean_bar_front_drink_drunk`（吧台前醉酒饮酒）、`lean_railing_front_dance_techno_med`（栏杆前跳电子舞） |
| 躺卧与休闲（Lying & Lounging） | 56 | 躺在沙滩椅、凉亭床、地面、长椅、沙发或台阶上；包含日光浴、睡觉、阅读、看手机、饮酒和昏睡等。 | `lying_beachchair_flat_sunbathe_faceup`（仰躺日光浴）、`lying_ground_onback_sleep_pillow`（地面仰卧枕头睡觉）、`lying_bench_passedout`（长椅昏睡） |
| 搬运道具（Carrying Props） | 55 | 拿起或放下箱子、工具、球杆、平板、清洁用品等物件。常见为配套的 `carry_pickup_*` 与 `carry_putdown_*` 条目。 | `carry_pickup_box_1`（拿起箱子）、`carry_putdown_tablet_table`（把平板放到桌上）、`carry_pickup_weedwacker`（拿起割草机） |
| 世界物件与机器（World Props & Machines） | 47 | 与世界物件或固定设施互动，包括 ATM、饮料机、烧烤炉、健身器材、热水浴池、垃圾桶、洗手池及维修设备。 | `prop_atm_withdrawal`（ATM 取款）、`prop_vendingmachine_drink`（饮料机）、`prop_sink_wash_hands`（水池洗手）、`prop_treadmill`（跑步机） |
| 载具场景（Vehicle Scenarios） | 35 | 车辆外部检查、清洁、擦拭、倚靠和修理类动作，也包括车辆内部的乘坐或阅读场景。 | `vehicle_exterior_car_clean_rims`（清洁轮圈）、`vehicle_exterior_car_lean_backonhood`（倚靠引擎盖）、`vehicle_interior_bus_sit_read_book`（公交车内坐着看书） |
| 物品使用（Item Use） | 16 | 与特定持有物品或可交互物品配套的坐、躺、倚靠等姿势；与一般姿势类别存在内容上的交叉。 | `itemuse_sit_bench`、`itemuse_sit_chair_leanback`、`itemuse_lying_beachchair_sunbathe` |
| 跪姿、游泳与动作（Kneeling, Swim & Action） | 38 | 跪地检查、焊接、使用工具、拍照、俯卧撑、呕吐、蹲姿、泳池边休息，以及少量动作/移动类场景。 | `kneel_photograph`（跪姿拍照）、`kneel_vomit_drunk`（醉酒呕吐）、`squat_ground`（地面蹲姿）、`swim_atedgeofpool_shallowend_faceup`（泳池浅水端仰躺） |
| 共享、轻量与动态（Shared, Lite & Dynamic） | 50 | `shared_*` 的通用坐、蹲、跪、躺姿；`lite_*` 的轻量环境场景；以及目录归类为 DPS/RSP 的动态场景条目。 | `shared_stand_feettogether_armsneutral`（双脚并拢自然站立）、`lite_stand_intoxicateddrugunresponsive`（失去反应的中毒/药物状态）、`dps_sit_ground`（DPS 地面坐姿）、`rsp_sit_bench`（RSP 长椅坐姿） |

## 名称与条目如何阅读

- **`raw_name`**：目录中的机器可读名称，例如 `stand_pee`。
- **`display`**：菜单使用的简化英文标签，例如 `Stand: Pee`。
- **`category`**：所属菜单分类。
- **`hash`**：启动场景时传给游戏的 32 位场景哈希。
- 常见名称片段包括 `sit`（坐）、`stand`（站）、`lean`（倚靠）、`lying`（躺）、`kneel`（跪）、`squat`（蹲）、`swim`（游泳）、`vehicle`（载具）、`prop`（物件）、`cellphone`（手机）、`drink`（饮酒）及 `smoke`（吸烟）。
- 名称中带有 `left`、`right`、`front`、`back`、`faceup`、`facedown` 等词时，通常表示朝向、身体侧面或姿势变体；具体效果仍应在游戏中核对。
- 目录分类主要方便浏览，并不等于游戏内部资源的唯一分类。相似动作可以同时出现在不同前缀或类别下。

## 如何播放，以及为什么可能失败

VISE 菜单通过场景哈希调用 `TASK_START_SCENARIO_IN_PLACE_HASH`（`0xEDD6EAB0ADB4ABC9`）在当前位置启动条目。部分场景也可由 `TASK_START_SCENARIO_AT_POSITION`（`0xCB50C32EB2E09E03`）指定位置和朝向。场景可能依赖附近的椅子、栏杆、机器、车辆或可用空间；即使哈希存在，也不保证在任意地点都能得到预期姿势。

运行结果还可能受角色模型、性别/骨架、场景条件、道具、游戏版本和启动参数影响。若动作不匹配、角色没有进入场景或游戏选择了不同变体，应视为适配限制，不要仅凭目录名称推断资源不存在或一定适用。

例如，目录中的 `stand_pee` 哈希为 **`0xA1FE7ED0`**。JasonPiss 将它作为 “Pee (Male)” 场景使用；目录条目本身没有给出另一条明确标注为 female 的小便场景。仅关闭模组的角色限制不会切换成女性动画，也不能据此判断游戏资源中绝对不存在其他未收录变体。

## 范围与来源

- **适用版本：**目录注释标记的 GTA VI Xbox 1.0.2.1 场景注册表。
- **目录规模：**742 项、10 类；各类数量合计为 742。
- **可调用性：**源码注释说明这些条目已对照 1.0.2.1 场景注册表，并可通过原地场景 native 启动。
- **数据来源：**[场景目录源码](../plugins/vise-menu/src/scenario_catalog.hpp)；其文件头注明数据来自 [`shyncf-source/gta6-runtime-hashes`](https://github.com/shyncf-source/gta6-runtime-hashes) 的 `data/scenarios.tsv`。
- **非覆盖范围：**此目录不等同于游戏的完整动画剪辑库，也不列出原始动画文件、片段时长、全部角色变体或每个场景的环境条件。文中中文解释是依据条目命名和类别描述所作的概括。
