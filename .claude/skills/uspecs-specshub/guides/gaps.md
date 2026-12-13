# Gaps of the model

A gap of the model is something the person asks to describe that the MetaModel cannot express as it is: no element or field types it, or a rule forbids describing it faithfully. It is about the skill, and the owner of the skill answers it; an open question is about the product, and a Stakeholder answers it in a `// TODO` ([BR-1](../rules/BR-1.md)). Never turn a gap into a `// TODO`, and never work around one in silence.

- Before you note a gap, test it: write the closest items the MetaModel has, run the checker on them, and look at what stays in words; only what no item, field, or rule can say, or what a rule refuses, is a gap
- Note each gap when you meet it, in Create, Transform, or Check, and go on with the closest form the MetaModel allows, such as the body of an item, a requirement in prose, or an extension; or leave the content out, and say so
- Watch for gaps such as these:
  - Content that no element types, such as the layout of a document, an algorithm, or a grant of access that is neither an operation on data, an entity grant, nor the use of a channel, a channel grant
  - A rule that blocks a faithful description, such as a state that no step writes, or a step that cannot say where it happens
  - A structure or a size that the format does not hold, such as several products in one, or more items than its flat folders and one overview keep readable
  - A distinction of the source that no field holds, such as a feature that a setting or a plan turns on; what is built and what is only planned is none, as it is traced down to the implementation
- Content that is not a PRD, such as technical design, an operational procedure, or a test hook of one environment, is no gap: leave it out, and note it under `## Left out` of `.coverage.md`, so that the person can give it another home
- Note each gap under `## Gaps of the model` of `.coverage.md`, as a `- [ ]` item: what was asked, then where it was seen, the element or the rule that falls short, by its qualified ID, e.g. `uspecs-specshub/Entity-BR-4`, the workaround in the specification, and a change to the skill that would close it, see [Coverage](../format/product.md#coverage); the file is kept across conversations, since the checker reads no dot-file ([BR-12](../rules/BR-12.md)), and its gaps are an input to the next version of SpecsHub
- In your answer, say how many items you added to `.coverage.md`, by section, and link it; when you met no gap, say so in a sentence
