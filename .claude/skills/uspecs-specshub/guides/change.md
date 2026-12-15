# Change

Change a specification that exists: add an item, change one, or convert a part of a source that its `.coverage.md` lists as not converted yet.

- Get what you need in a few calls ([What to read](../SKILL.md#what-to-read)): `uspecs.py metamodel` for the kinds of item you write; `uspecs.py find` for the items the change is about; `uspecs.py show` for those items and their neighbours, such as a similar item to follow
- Write the items as the MetaModel and the format say; give each one its upstream, the source or the Stakeholder it comes from, see [Sources](sources.md); a new item is `status: proposed`, unless the person says otherwise
- Reserve the numbers of the new numbered items before writing them, see [Reserve IDs](../SKILL.md#reserve-ids); an item that changes keeps its ID
- What nobody knows yet becomes a `// TODO` in the item it concerns, naming who answers it, as the other marks of the specification do ([BR-1](../rules/BR-1.md), [BR-23](../rules/BR-23.md)); never invent a rule or a requirement
- A change of what a flagged Scenario checks, its own or that of its path, its requirement, or its use case, takes off its flag, `@implemented` or `@verified`, as the code does not do it yet; the plan of the change that implements it sets it again. A change of words alone leaves it. A flag left on by mistake, `uspecs.py stale` lists, see [Flags](../SKILL.md#flags)
- What an item states already is changed there, not stated again in another ([BR-7](../rules/BR-7.md))
- Bring `.coverage.md` up to date: what is now converted, under Not converted yet; a source you read, under Sources; and a gap of the model you meet, see [Gaps of the model](gaps.md) and [Coverage](../format/product.md#coverage)
- Run the [checker](../SKILL.md#verify) until it passes, then [Check](check.md) what you changed
