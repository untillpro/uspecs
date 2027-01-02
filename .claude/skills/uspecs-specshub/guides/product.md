# Product

Update the specification of a product that exists, by a prompt or while a [change](change.md) is discussed: add an item, change one, or convert a part of a source that its `.coverage.md` lists as not converted yet.

- Get what you need in a few calls ([What to read](../SKILL.md#what-to-read)): `uspecs.py metamodel` for the kinds of item you write; `uspecs.py find` for the items the change is about; `uspecs.py show` for those items and their neighbours, such as a similar item to follow
- Write the items as the MetaModel and the format say, a goal as [Goals](goals.md) says; give each one its upstream, the source, the Stakeholder, or the TargetGroup it comes from, see [Sources](sources.md); a new item is `status: proposed`, unless the person says otherwise
- Reserve the numbers of the new numbered items before writing them, see [Reserve IDs](../SKILL.md#reserve-ids); an item that changes keeps its ID
- For each behaviour added or changed, read the items it links, those that link it, and those that `uspecs.py find` gives for its subject, and compare them with it by [BR-32](../rules/BR-32.md): an item that links another may contradict it
- What nobody knows yet, and every other [semantic problem](../glossary.md#semantic-problem) that the sources do not settle, becomes an [open question](../glossary.md#open-question) in the item it concerns, with its kind, severity, and evidence, naming who answers it, as the other questions of the specification do ([BR-1](../rules/BR-1.md), [BR-23](../rules/BR-23.md)); never invent a rule or a requirement
- A change of what a flagged Scenario checks, its own or that of its path, its requirement, or its use case, takes off its flag, `@implemented` or `@verified`, as the code does not do it yet; the plan of the change that implements it sets it again. A change of words alone leaves it. A flag left on by mistake, `uspecs.py stale` lists, see [Flags](code.md#flags)
- What an item states already is changed there, not stated again in another ([BR-7](../rules/BR-7.md))
- Bring `.coverage.md` up to date: what is now converted, under Not converted yet; a source you read, under Sources; and a gap of the model you meet, see [Gaps of the model](gaps.md) and [Coverage](../format/product.md#coverage)
- Run the [checker](../SKILL.md#verify) until it passes, then [Check](check.md) what you changed
- A change that wrote or changed items in more than one file ends with the [review](review.md#review-what-was-written), and its report
