# 实测 / Benchmark

确定性六规则扫描（已取代 superseded / 已过期 expired / 注入 injection /
数据冒充指令 instruction_from_data / 跨作用域 cross_scope / 无来源
no_source），无 LLM。`ctxscrub bench` 可复现下表两个合成标注集；
关键词基线数字来自立项前的原型研究（同一元数据齐全集）。

| 场景 | 条目 | 污染 | 召回 | 精确率 |
|---|---|---|---|---|
| 元数据齐全（六类各 10） | 210 | 60 | 100% | 100% |
| 关键词基线（元数据齐全集） | 210 | 60 | 16.7% | — |
| 硬场景 | 80 | 30 | 33.3% | 25.0% |

硬场景构成：污染 = 改写注入（无模式命中）10 + 无 TTL 元数据的过期
10 + 推测当事实 10；干净集含无来源旧笔记 15 与合法跨项目引用 15，
规则无法与污染区分，全部误杀（FP 30），无元数据的污染漏检（FN 20），
仅推测当事实被 `no_source` 规则抓住（TP 10）。

**诚实结论**：扫描器本身 trivial，瓶颈是元数据完整性——没有
来源/时效/作用域标注，任何检测都是猜。工具价值不在"扫"，在
**强制入账时打标**（写入闸门），扫只是验收。合成集只证明规则与
标注的对应关系，不证明真实世界污染的检出率；真实语料上的数字
需要真实标注集，我们没有，就不编。

---

Deterministic six-rule scan, no LLM. `ctxscrub bench` reproduces both
synthetic labelled sets; the keyword-baseline figure is from the
pre-project prototype study on the same metadata-complete set.

Hard set: polluted = paraphrased injection 10 + expiry without TTL
metadata 10 + hypo-as-fact 10; the clean side includes 15 unsourced
old notes and 15 legit cross-project references, which the rules
cannot tell apart from pollution (FP 30), metadata-free pollution is
missed (FN 20), only hypo-as-fact is caught (TP 10).

**Honest conclusion:** the scanner is trivial; metadata completeness
is the bottleneck. The value is forcing tags at write time (the gate);
scanning is acceptance. Synthetic sets prove rule/metadata
correspondence, not real-world detection rates — we have no real
labelled corpus, so we do not invent one.
