# Marquage 语法解析器缺陷修复报告

- 版本：0.1.1（工作区快照）
- 范围：`marquage_lib` 的 lexer / parser / 错误类型，以及与解析相关的数据转换
- 结论：**合法输入不会被误判**，但存在 2 类进程级崩溃（panic、栈溢出）、3 类词法不一致，以及若干诊断/附带缺陷。本次全部修复。

## 1. 问题清单

| 编号 | 级别 | 问题 | 位置 |
|:--:|:--:|---|---|
| P1 | P0 | 非法数字字面量触发 `unwrap` panic | `parse/lexer.rs` 数字处理分支 |
| P2 | P0 | 连续注释行导致递归栈溢出（进程 abort） | `parse/lexer.rs` `#` 分支 |
| P3 | P0 | 深层嵌套对象/数组导致递归栈溢出（进程 abort） | `parse/parser.rs` `parse_object` / `parse_array` |
| P4 | P1 | `-.5` 被当作浮点，而 `.5`、`-0.`、`1.` 是 raw string（点号前不校验数字） | `parse/lexer.rs` `handle_number` |
| P5 | P1 | Tab 既被当作空白跳过，又不会终止 raw string / 关键字，导致 key 里混入 Tab | `parse/lexer.rs` 三处终止集合 + `is_keyword_boundary` |
| P6 | P1 | 只认 LF 作为行尾：裸 CR 文件中注释吞掉整篇文档，且行号恒为 1 | `parse/lexer.rs` `handle_comment` / `skipping_advance` |
| P7 | P2 | `ExpectValue` 错误文案写成 "Expect a key" | `parse/error.rs` |
| P8 | P2 | `UnexpectedInterruption` 无 span；`NonNumberAfterDot`、`IncompleteEscape` 从未构造 | `parse/error.rs`、`parse/lexer.rs` |
| P9 | P2 | 引号字符串中每个转义只让列号 +1，后续 token 列号偏移 | `parse/lexer.rs` `handle_quoted_string` |
| P10 | P2 | `Map::with_capacity` 断言写反 | `collections.rs` |
| P11 | P3 | `Position::subtract_line_by` 实际做加法 | `parse/position.rs` |
| P12 | P2 | 整数解析/生成使用 `as` 静默截断（`u8` 解析 300 → 44；`u64`/`u128` 生成截断到 `u32`） | `data/value.rs`、`data/from.rs` |

## 2. 证据（修复前实测）

临时测试位于 `marquage_lib/tests/`，验证后已删除，未留在仓库。

1. **P1**：`catch_unwind` 捕获到 panic
   - `a = -;`、`a = - ;`
   - `a = 4294967296;`（u32 溢出，纳秒时间戳常见）
   - `a = -2147483649;`（i32 溢出）
2. **P2**：10 万行连续 `#` 注释后接 `a = 1;`：
   ```
   thread '...' has overflowed its stack
   process didn't exit successfully (STATUS_STACK_OVERFLOW)
   ```
3. **P3**：`a = ` + 10 万层 `[` … `]`：同样 `STATUS_STACK_OVERFLOW`
4. **P4**：`a = -.5;` → `FloatNumber(-0.5)`；`a = .5;` → `RawString(".5")`；`a = -0.;` → `RawString("-0.")`
5. **P5**：`a\t= 1;` 的 key 是 `"a\t"`；`a = true\t;` 是 `RawString("true\t")`；`a = 1\t;` 是 `RawString("1\t")`
6. **P6**：`"# c\ra = 1;\r"` 解析结果为空对象（无任何报错）
7. **P7**：`from_str("a = ;")` 的错误信息包含 "Expect a key"
8. **P12**：`<u8 as Parseable>::parse(UnsignedIntegerNumber(300))` → `44`

## 3. 修复方案

| 编号 | 方案 |
|:--:|---|
| P1 | 用 `LexerError::InvalidNumber { span }` 取代三处 `unwrap`；`-` 后无数字、整数溢出、浮点解析失败都返回带 span 的错误 |
| P2 | 把 `lex()` 改为循环：遇到 `#` 时 `handle_comment()` 后 `continue`，不再递归 |
| P3 | parser 增加嵌套深度计数与上限 `256`；超限返回 `ParserError::NestingTooDeep`，不再依赖栈深度 |
| P4 | `handle_number` 记录“点号前是否已有数字”：无数字时 `-.5` 回退为 raw string，与 `.5` 一致 |
| P5 | 把 `\t` 加入数字/raw string 的终止集合和关键字边界，Tab 与空格语义统一 |
| P6 | 注释在 CR 或 LF 处结束；裸 CR 也推进行号（CRLF 仍算一行） |
| P7 | 文案改为 "Expect a value" |
| P8 | `UnexpectedInterruption` 增加 `span`；删除两个未使用变体 |
| P9 | 转义分支为反斜杠本身也 `add_column` |
| P10 | 断言改为 `assert!(n != 0, "n cannot be zero")` |
| P11 | `self.0 += step` 改为 `-=` |
| P12 | 解析改用 `TryFrom`（越界返回 `IncompatibleType`）；生成侧越界时以明确信息 panic，不再静默截断 |

## 4. 不修改的行为（保留语义）

以下两项是刻意的词法设计，不属于缺陷，本次不改，仅记录：

- **`#` 会终止 raw string 并开启注释**：`url = http://x/#frag;` 中 `#frag;` 会被当注释吃掉，导致 `ExpectSemicolon`。含 `#` 的值必须加引号。
- **数字前缀回退**：`1.5e3`、`0x10`、`+1` 不是数字，而是 raw string；转换为 `f32`/整数类型时会得到 `IncompatibleType`。

边界情况仍为错误（不变）：括号 `(` `)` 保留不用；顶层必须是对象体；对象值后禁止分号。

## 5. 验证结果

验证方式：回归测试已固化在 `marquage_lib/tests/parser_robustness.rs`（10 个用例）和 `parse/position.rs` 的单元测试中，另跑全量构建、测试与 clippy。

| 命令 | 结果 |
|---|---|
| `cargo build --workspace` | 通过 |
| `cargo test --workspace` | 通过（原有单元测试与 doctest 全部通过，无回归） |
| `cargo clippy --workspace --all-targets` | 无警告 |

逐项验证：

| 编号 | 修复后行为（实测） |
|:--:|---|
| P1 | `a = -;`、`a = - ;`、`a = 4294967296;`、`a = -2147483649;` 均返回 `Invalid number` 错误，`catch_unwind` 未捕获到 panic |
| P2 | 10 万行连续注释 + `a = 1;` 正常解析 |
| P3 | 10 万层 `[` 返回 `NestingTooDeep`（提示上限 256），不再栈溢出；200 层嵌套仍正常解析 |
| P4 | `-.5`、`.5`、`-0.` 均为 `RawString`；`1.5`、`-1.5` 仍为 `FloatNumber` |
| P5 | `a\t= 1;` 的 key 为 `"a"`；`a = true\t;` 为 `Boolean(true)`；`a = 1\t;` 为整数 1 |
| P6 | `"# c\ra = 1;\r"` 解析出 `a = 1`；CRLF 同样正确；CR 文件中的错误行号为第 2 行 |
| P7 | `a = ;` 的错误信息为 "Expect a value" |
| P8 | 未闭合引号报错包含 `line 1, column 5` |
| P9 | `a = "a\nb"; b = ;` 报错列为 17（修复前为 16） |
| P10 | `Map::with_capacity(8)` 正常，`with_capacity(0)` 按文档 panic |
| P11 | `Position(5,3).subtract_line_by(2) == (3,1)` |
| P12 | `u8` 解析 300 返回 `IncompatibleType`；`u64` 超出 `u32` 时生成侧以明确信息 panic，不再静默截断 |

## 6. 兼容性影响

以下属于可观察到的行为变化，版本仍为 0.1.x，按缺陷修复处理：

- `LexerError::UnexpectedInterruption` 由无字段变为携带 `span`；新增 `LexerError::InvalidNumber`；删除从未构造的 `NonNumberAfterDot`、`IncompleteEscape`。
- 新增 `ParserError::NestingTooDeep`。
- Tab 现在与空格等价（此前会被吞进 key / raw string / 数字）。
- `-.5` 由浮点数变为 raw string（与 `.5`、`-0.` 统一）。
- 整数越界字面量由 panic 变为错误；生成方向越界由静默截断变为带信息 panic。
- `Map::with_capacity(0)` 由可用变为 panic，`with_capacity(n>0)` 由 panic 变为可用（与文档一致）。
