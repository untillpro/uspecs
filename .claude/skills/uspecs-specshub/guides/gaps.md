# Gaps of the model

A gap of the model is something the person asks to describe that the MetaModel cannot express as it is: no element or field types it, or a rule forbids describing it faithfully. It is about the skill, and the owner of the skill answers it; an open question is about the product, and a Stakeholder answers it, an [open question](../glossary.md#open-question) ([BR-1](../rules/BR-1.md)), of the kind `gap` when the specification says nothing of a situation that will occur, see [Gap](../glossary.md#gap); so a gap of the model is always called by its full name outside this guide. Never turn a gap of the model into an open question, and never work around one in silence.

- Before you note a gap, test it: write the closest items the MetaModel has, run the checker on them, and look at what stays in words; only what no item, field, or rule can say, or what a rule refuses, is a gap
- Before you work around a gap, read `## Proposals to improve the model` of `.coverage.md`, and of the other products of the hub: when a proposal of this one matches it, write the workaround of its Before, and add where you saw it to `Seen in` of its file, rather than a new proposal; when one of another product does, write its workaround too, in a proposal of this one that names it
- Note each gap when you meet it, in Create, Transform, or Check, and go on with the closest form the MetaModel allows, such as the body of an item, a requirement in prose, or an extension; or leave the content out, and say so
- Watch for gaps such as these:
  - Content that no element types, such as the layout of a document, an algorithm, or a grant of access that is neither an operation on data, an entity grant, nor the use of a channel, a channel grant
  - A rule that blocks a faithful description, such as a state that no step writes, or a step that cannot say where it happens
  - A structure or a size that the format does not hold, such as several products in one, or more items than its flat folders and one overview keep readable
  - A distinction of the source that no field holds, such as a feature that a setting or a plan turns on; what is built and what is only planned is none, as the Scenarios are flagged, see [Scenario-BR-7](../metamodel/Scenario.md#scenario-br-7-it-has-one-flag-at-most-and-only-while-it-is-approved)
- Content that is not a PRD, such as technical design, an operational procedure, or a test hook of one environment, is no gap: leave it out, and note it under `## Left out` of `.coverage.md`, so that the person can give it another home

## Two kinds

Note each gap in `.coverage.md` as one of two kinds, see [Coverage](../format/product.md#coverage); the file is kept across conversations, since the checker reads no dot-file ([BR-12](../rules/BR-12.md)), and its gaps are an input to the next version of SpecsHub.

- Critical: what the specification cannot say, not even in words, as a rule refuses it, or as the closest form makes it mean something else; its content is left out or distorted. Note it under `## Critical`, as a `- [ ]` item: what was asked, then `Seen in`, `Rule`, by its qualified ID, e.g. `uspecs-specshub/Entity-BR-4`, or none, `Met in`, `Lost`, what is left out or distorted, and `Change`, the change to the skill that would close it. It blocks nothing: the person decides
- A proposal: a gap that the specification says in words, by a workaround. Write it as a file of `.proposals/`, beside `.coverage.md`, `P-<n>-<slug>.md`, numbered on from the highest that `.proposals/` or the lines of `## Proposals to improve the model` hold: its Problem, Before, the workaround as the specification has it, After, the same items once the model changes, and Change, the change to the skill; then a line under `## Proposals to improve the model` that links it
- A gap that another product of the hub meets too has a proposal in each, which names the other in its `Seen in`

## Rank the proposals

List the open proposals the most important first, then the checked ones, and rank them again whenever you add one. Weigh what the workaround loses or bends, how many items and how many specifications it touches, and the cost of the change to the skill; the line of each says why it stands where it does, in a few words, e.g. `-- 1 requirement and 1 Entity bend it; a small change, once a second case comes`.

## The version a gap was met in

Each critical item and each proposal names the version of SpecsHub it was met in, `Met in: specshub <version>`, the version of the skill when you note it, in its item and in the Problem of its file; a gap met before the versions had a number says `Met in: before specshub 0.6`, and is read from 0.6 on. When the skill is newer than the `Met in` of an open gap, read the sections of [CHANGELOG.md](../CHANGELOG.md) of the versions after it: when one closes the gap, rewrite the workaround in the new form, check the item, and name that version, `Closed in: specshub <version>`; when the gap stays, say so in your answer.

## Closed or dropped

An item is checked, `- [x]`, once a version of SpecsHub closes it, `Closed in`, or dropped with a word why. It stays, with its file, until the person removes it; the After of a closed proposal is then what the specification has. A gap checked before 0.27, when `## Gaps of the model` held it, stays a line of its own under `## Proposals to improve the model`, with no number and no file.

## In your answer

Report each critical item first, as a failure: what the specification cannot say, and where. Then say how many items you added to `.coverage.md`, by section, and link it; when you met no gap, say so in a sentence.
