# Change

Do what a person wants to be different: what is small by a prompt, and what is larger as a change, with a folder of its own, written as [Change](../format/change.md) says. Nobody has to start a change; when in doubt, work by the prompt.

## Work by a prompt

1. Find the specifications and the code that the prompt touches, and the rules that hold for them
2. When the work is large, e.g. in several repositories, suggest to start a change; go on by the prompt when the person wants so
3. When something that the work depends on is not decided, propose an answer, and ask
4. Update the specifications, the code, and the tests: a product by [Product](product.md), a project by [Project](project.md), the code by [Code](code.md)
5. Run the tests and the checks, and [review](review.md) what you have updated; correct what fails, and run them again; when you cannot make one pass, say what fails, and why
6. Show what you have updated, which checks have passed, and what is still open; when the person wants something different, update it, check it, and show it again

### Only what the prompt needs

Update the specification when what it says is no longer so, the code when it has to do something else, and the tests of what the code now does. A prompt may need one of them alone, e.g. a correction of the code that makes it do what the specification says already.

### Nothing stays of a prompt but the commits

Work by a prompt has no folder, no document, and no plan. Commit, push, and merge it as the person asks, or as the rules of their project say.

## Start a change

1. Find the hubs that the change touches, one or several, and look whether a change for the same is there already; if so, show it, and ask whether to go on with it, or what is different in the new one
2. Make its folder, and in it `_change.md` with its name, its hubs, Why, and Outcome; from an issue, when the person names one. Propose both when they are not clear, a sentence each
3. Make the branch and the worktree of every hub that is known, `uspecs.py branch <hub> <ID of the change> --change <folder>`, which links each worktree in `.repos/` of the folder; when one cannot be made, say why, and leave the folder as it is
4. Show the change, and propose what to discuss first

### Every hub that is known gets its branch at once

All branches of a change have the same name, its ID. A hub that is found later is written into `_change.md`, and gets its branch then, and a repository of code when its code starts.

### Work through the real path

The links in `.repos/` are for people, to find all that a change touches. Run tools on the worktree itself, whose path is short, as some tools cannot open a long one.

## Discuss a change

Work out with the person what the change is, as often and as long as they like.

- **The scope**: find what else the change touches, and propose what to add, to leave out, or to do later, as a follow-up. Mount a repository that is only read, `uspecs.py mount <hub> <name>`
- **The questions**: say so when you have no question, and make none up
- **The documents**: keep Outcome, Output, and the links of `_change.md` up to date, and make an artifact when the person asks for one
- **Begin with what is open**: when you go on with a change, read its open questions and ideas first; on another computer, make the worktrees of its `hubs` again, by the same command

### Write a question down before you ask it

A question about the change, what it is or how it is done, goes into `questions.md` first, as one that is asked in a conversation alone is lost. Write its answer there as soon as it is given. What the specifications or the code can answer is no question: find it out.

### A question shows a choice

Give each question a solution and one alternative at least, each with its gain and its cost, so that the person can decide without asking back. When they have an answer of their own, it becomes the solution, and what you proposed an alternative.

### A person decides

Mark a question as answered only when a person has decided it. When they want to decide it again, open it, and show what was written by the old answer. When they do not decide yet, leave it open, and go on with what does not depend on it.

### The ideas are the team's

Never change the title or the text of an idea. Propose what becomes of each: a part of the change, a question, a follow-up, or dropped; close it as the person decides. No plan is implemented while one is open.

### Update the specifications at once

Write what is decided into the specifications, in the worktrees of the change, with no plan, as git shows what is different, and run the [checker](../SKILL.md#verify) on them, and `uspecs.py change check <folder>` on the documents of the change, until both find no error. Write no code in a discussion; a new component is written into the specification of its project together with its code.

### Stage what is agreed

Stage what the person has agreed to, and leave what is new unstaged, so that they see in git what they still have to look at. When they want something different, correct it, and show it again. Commit only when they ask for it, and push only when they ask for that.

## When it is finished

A change is finished when everything that it changes is merged into the default branches by pull requests, also when it has no plan, its branches and worktrees are deleted, and none of its questions, ideas, and follow-ups is open. What happens to its folder then, e.g. that it is archived, is up to the team; so is that of a change that is no longer wanted: say what is not committed, and ask what to keep.
