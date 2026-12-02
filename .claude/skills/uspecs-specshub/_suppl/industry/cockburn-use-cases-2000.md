# Cockburn, Writing Effective Use Cases

Writing Effective Use Cases (Addison-Wesley, 2001) treats a use case as a contract for the behaviour of a system, written as prose and not drawn as a diagram. Its main advice is to write only as much as the project needs: name the goals first, then add detail in stages. Use cases come from Ivar Jacobson; Cockburn added the Actors and Goals model in 1994, and the Stakeholders and Interests model in this book.

Refs:

- [Sample pages from the publisher: contents and chapter 3](https://ptgmedia.pearsoncmg.com/images/9780201702255/samplepages/0201702258.pdf)
- [Pre-publication draft #3, 2000, abridged](https://kurzy.kpi.fei.tuke.sk/zsi/resources/CockburnBookDraft.pdf)
- [Use case, Wikipedia](https://en.wikipedia.org/wiki/Use_case)
- [Larman, Applying UML and Patterns, 2nd edition, chapter 6, a course copy](https://courses.cs.duke.edu/cps108/spring04/readings/usecaseslarman.pdf) -- presents the fully dressed format as "the usecases.org format", after Cockburn's site

## Concepts

What a use case is, and who takes part.

### What a use case is

A use case captures a contract between the stakeholders of a system about its behaviour. It describes how the system responds to a request from one of the stakeholders, the primary actor, who wants to reach a goal. Different sequences of behaviour, called scenarios, unfold depending on the request and the conditions around it. The use case collects all of them.

- The name of a use case is the goal of its primary actor, as a short active verb phrase
- A use case has two exits: the goal is delivered, or it is abandoned
- Three things must be clear for every use case
  - Scope: which system is under discussion
  - Primary actor: who has the goal
  - Level: how high or low that goal is
- Two models say what to write
  - Actors and Goals: an actor with a goal calls on a responsibility of the system. This says how to write the sentences
  - Stakeholders and Interests: the system protects the interests of every stakeholder, also of those who are not present. This says what to include and what to leave out
- Every step is one of three kinds of action
  - An interaction between two actors, to further a goal
  - A validation, to protect a stakeholder
  - An internal state change, on behalf of a stakeholder
- A use case is text. The UML diagram of ellipses is a table of contents and a context diagram, and it cannot replace the text

### Actors and stakeholders

- **Actor**: anything with behaviour: a person, an organization, a program, a machine
- **Stakeholder**: someone with a vested interest in the behaviour of the system, even if they never interact with it
- **Primary actor**: the stakeholder who calls on the system to deliver a goal. Often, but not always, the one who triggers the use case
- **Supporting actor**: an external actor that provides a service to the system, such as a printer, a web service, or another organization. Earlier called secondary actor
- **Off-stage actor**: a stakeholder who is not the primary actor, such as the owner of the system or a regulator. Their interests show up as the validations the system runs, the logs it keeps, and the business rules it enforces
- **System under discussion (SuD)**: the system itself, named in the Scope field
- **Internal actor**: a component inside the SuD. Only a white-box use case mentions it

### Scenarios, steps, and extensions

- **Scenario**: a sequence of actions and interactions that occurs under certain conditions, written without ifs or branching
- **Main success scenario**: the one scenario written in full, from the trigger to completion, in which nothing goes wrong. It takes 3 to 9 steps
- **Action step**: the unit of writing, typically one sentence about the behaviour of one actor. Guidelines for a step:
  - Use simple grammar
  - Show clearly who has the ball
  - Write from a bird's eye view
  - Show the process moving forward
  - Show the actor's intent, not the movements: no user interface details
  - Include a reasonable set of actions
  - "Validate", don't "check whether"
  - Optionally mention the timing
- **Extension**: a scenario fragment that starts on a particular condition in another scenario
  - The condition says what the system detected. List every condition that the system can detect and must handle
  - An extension takes the number of the step it alters and a letter: 2a, 2b. Its handling steps are 2a1, 2a2
  - It ends back in the main success scenario, at a separate success exit, or in failure
  - Listing the conditions and writing the handling are two separate stages. Missing requirements are found here: a new stakeholder, goal, or business rule
- **Sub use case**: a use case named in a step of another one, written underlined or in italics. In UML the calling use case includes it. Every step captures a goal, so any step can be unfolded into a use case of its own
- **Extension use case**: a use case that interrupts another one on a condition. It is for a base use case that should not name all its interruptions. Appendix A recommends staying away from the UML extends relation

## Scope and level

How big a use case is.

### Design scope

- **Enterprise** (building): the SuD is an organization. A business use case has this scope
- **System** (box): the SuD is the hardware or software you are charged with building
- **Subsystem** (bolt): the SuD is a part of that system
- A black-box use case does not mention what is inside the SuD; it is the form for system requirements. A white-box use case does; it is the form for business process modelling
- Label every use case with its scope and its level. The icons are optional, the labels are not
- **Outermost use case**: a summary use case at the widest scope that still has the primary actor outside it. A system typically has two to five of them
- Four work products bind the scope, and they change together
  - Vision statement
  - Design scope drawing
  - In/out list: a table of topics, each marked in or out of scope
  - Actor-goal list: every primary actor with its goals and their priority. It is the lowest level of precision in describing the behaviour of the system

### Goal levels

- **Summary** (white; cloud or kite): involves several user goals and runs over hours, days, or years. It shows the context of the user goals, their order over a life cycle, and a table of contents for the use cases below
- **User goal** (blue; sea level): the goal the primary actor has in trying to get work done. This is the level that matters most
  - Test: can the primary actor go away happy after having done this?
  - Usually one person, one sitting, 2 to 20 minutes
  - The list of user goals is the shortest summary of what the system does, and the basis for priorities, estimates, and releases
- **Subfunction** (indigo; fish): a part of a user goal, such as "Find a customer" or "Log in". Write one only when it is needed for readability or when many use cases use it
  - Black (clam): a goal too low to be a use case, such as "Hit tab key"
- To find a higher level, ask why the actor does this. To find a lower one, ask how
- Finding the right level is the hardest thing about use cases. Writing at too low a level is one of the most common mistakes

## Formats

How a use case is written down.

### Formats and precision

How much to write is a choice of each project, and neither end is wrong: a large or mission-critical project needs more ceremony than a small team whose mistakes are cheap to fix.

- **Use case brief**: two to six sentences, mentioning only the most significant activity and failures. It can be a table row next to the actor and the goal. Some teams never write more
- **Casual**: a paragraph or two of prose, without the full template and without numbered steps
- **Fully dressed**: the full template, with numbered steps and extensions
- A project needs at least two templates: a casual one for low ceremony and a fully dressed one for high ceremony
- The preferred style is one column of text, numbered steps, no if statements, and extensions numbered 2a, 2a1
- Work breadth first, in four stages of precision, and pause after each
  1. Actors and goals
  2. Use case brief or main success scenario
  3. Failure conditions
  4. Failure handling
- **Usage narrative**: one concrete story of an actor using the system. It is a warm-up and not a use case
- An XP user story is close to a use case brief: a promise of a later conversation. That works only when the people who own the requirements sit with the developers

### Parts of a fully dressed use case

The template, in order:

- **Name**: the goal as a short active verb phrase
- **Context of use**: a longer statement of the goal, if needed. Some examples call it Goal in context
- **Scope**: the system under discussion
- **Level**: summary, user goal, or subfunction
- **Primary actor**: a role name
- **Stakeholders and interests**: who cares about this use case, and what each of them wants from it
- **Precondition**: what is already true when the use case starts
- **Minimal guarantees**: how the interests are protected under every exit, also on failure
- **Success guarantees**: the state of the world when the goal succeeds
- **Trigger**: what starts the use case. It can be a time event
- **Main success scenario**: the steps from the trigger to the delivery of the goal
- **Extensions**: what can happen differently, each tied to the step where it is detected
- **Technology and data variations list**: different ways of doing the same step. What happens is the same, how it is done varies
- **Related information**: whatever the project needs, such as priority, frequency of use, and open issues

### The fully dressed format, written out

The layout that Cockburn prefers is one column of text, numbered steps, and no if statements. The fields of the template come first, then the main success scenario, then the extensions.

Example, invented for this note:

```text
USE CASE: Withdraw cash
Scope: the ATM
Level: user goal
Primary actor: account holder
Stakeholders and interests:
  Account holder: wants the cash, and no debit without it
  Bank: wants to pay out only money that the account holds
Precondition: the ATM is in service
Minimal guarantee: every attempt is logged; the account is debited only for cash that was dispensed
Success guarantee: the account holder has the cash, and the account is debited
Trigger: the account holder inserts a card

Main success scenario:
1. Account holder inserts a card and enters the PIN.
2. ATM validates the card and the PIN.
3. Account holder chooses an amount.
4. ATM validates that the account holds the amount.
5. ATM dispenses the cash and debits the account.
6. ATM returns the card.

Extensions:
*a. At any time, the account holder cancels: ATM returns the card. Fail!
2a. The PIN is wrong:
    2a1. ATM asks for the PIN again.
    2a2. Account holder enters the PIN; the use case continues at step 2.
2b. The card is reported stolen:
    2b1. ATM keeps the card and informs the bank. Fail!
4a. The account does not hold the amount:
    4a1. ATM shows the amount that is available; the use case continues at step 3.
3-5a. The connection to the bank is lost: ATM returns the card and logs the attempt. Fail!

Technology and data variations:
1. The card is a magnetic stripe card, a chip card, or a phone.
```

How to read the numbers:

- `3`: a step of the main success scenario
- `2a`: an extension, which is a condition detected at step 2, followed by a colon. `2b` is a second condition at the same step
- `2a1`, `2a2`: the steps that handle 2a, indented under it. A short handling can stand on the line of the condition
- `3-5a`: a condition that can arise within a range of steps
- `*a`: a condition that can arise at any step
- A step that names another use case calls it as a sub use case: the name is underlined, or its number follows in brackets, as in "(Use Case 14)"

How to read the paths:

- The main success scenario is one path: 1 to 6
- Each extension adds a path: the steps up to the one it names, then its handling. With a wrong PIN: 1, 2, 2a1, 2a2, then on from 2
- An extension ends in one of three ways: back in the main success scenario, at a separate success exit, or in failure. Back in the main success scenario is the default; the book's examples mark the other two as "Success!" and "Fail!"

Where each part comes from:

- The book: the layout, the template, the numbers 2a and 2a1, the handling on one line, the marks for a sub use case, "Success!" and "Fail!", and the three endings
- Larman's chapter: `*a`, the range of steps, and the default ending. Larman numbers the handling steps 1, 2 under the extension, where Cockburn writes 2a1, 2a2

### Rules for extensions

An extension has two parts: a condition, and the handling of it. The examples continue the use case "Withdraw cash" above, and are invented for this note.

**The condition is a header, and the handling is steps.** The condition says what was detected, and ends with a colon. It does nothing itself, so it is not a step. The steps of the handling are indented under it.

```text
2a. The PIN is wrong:                        the condition, a header
    2a1. ATM asks for the PIN again.         a step of the handling
    2a2. Account holder enters the PIN.      a step of the handling
```

**A short handling can stand on the line of the condition.** The header and its only step then share one line and one number.

```text
2b. The card is reported stolen: ATM keeps the card and informs the bank. Fail!
```

**The label says where the condition is detected.** It is the number of the step, and a letter that tells the conditions of one step apart.

```text
2a.   The PIN is wrong:                           detected at step 2
2b.   The card is reported stolen:                a second condition at step 2
3-5a. The connection to the bank is lost:         can arise at steps 3 to 5
*a.   At any time, the account holder cancels:    can arise at any step
```

**A condition is a failure or another course.** Both are written in the same way.

```text
4a. The account does not hold the amount:                  a failure
3a. Account holder wants an amount that is not offered:    another course
```

**A condition is something detected, not an inference.** It names what the system or an actor can observe.

```text
Good: 3-5a. ATM gets no answer from the bank:
Poor: 3-5a. The network of the bank is down:
```

**A step never says "if".** The step states what happens when all goes well, and the branch is an extension.

```text
Poor: 4. If the account holds the amount, ATM dispenses the cash; otherwise it shows the amount that is available.

Good: 4. ATM validates that the account holds the amount.
      4a. The account does not hold the amount:
          4a1. ATM shows the amount that is available.
```

**Every extension has an ending.** Back in the main success scenario is the default; the other two endings are marked.

```text
Back in the main success scenario:
  2a2. Account holder enters the PIN; the use case continues at step 2.
A separate success exit:
  5b1. ATM dispenses the amount in other notes, debits the account, and returns the card. Success!
Failure:
  2b1. ATM keeps the card and informs the bank. Fail!
```

**A failure inside the handling is an extension of that handling step.** It sits one level deeper.

```text
2a. The PIN is wrong:
    1. ATM asks for the PIN again.
    2. Account holder enters the PIN.
       2a. The PIN is wrong for the third time:
           1. ATM keeps the card. Fail!
```

This example uses Larman's numbers, where the steps of a handling start again at 1. How Cockburn numbers a nested extension was not checked.

**The conditions are listed before any handling is written.** The first pass lists every condition that the system can detect and must handle. The second pass writes the handling of each.

```text
*a.   At any time, the account holder cancels:
2a.   The PIN is wrong:
2b.   The card is reported stolen:
4a.   The account does not hold the amount:
3-5a. The connection to the bank is lost:
```

The book has two more steps for this list, "Rationalize the extensions list" and "Roll up failures"; only their titles were read.

**A complex extension becomes a use case of its own.** The extension then only names it.

```text
6a. Account holder asks for a receipt by e-mail: Account holder sets up e-mail receipts (UC Set up e-mail receipts).
```

Where each rule comes from:

- The book: the two parts, the label, the handling on one line, another course as an extension, no if statements, the three endings with their marks, the two passes, and a use case made from an extension
- Larman's chapter: the range of steps, `*a`, the default ending, the contrast between a condition and an inference, and the nested extension

## Process

How use cases are produced, and where they fit.

### Writing process

1. Name the scope and boundaries of the system
2. Brainstorm and list the primary actors
3. Brainstorm and list all user goals for the system
4. Capture the outermost summary use cases
5. Reconsider and revise the summary use cases
6. Select one use case to expand
7. Capture stakeholders and interests, preconditions and guarantees
8. Write the main success scenario
9. Brainstorm and list all extension conditions
10. Write the extension-handling steps
11. Extract complex flows to sub use cases; merge trivial sub use cases
12. Readjust the set: add, subtract, merge

The work is done when:

- All primary actors and all user goals are named
- Every trigger is captured, as a use case trigger or as an extension condition
- All user-goal use cases are written, with the summary and subfunction use cases they need
- The sponsors can tell whether each use case is delivered, the users accept the behaviour, and the developers agree they can build it

### Use cases and the other requirements

- Use cases really are requirements: all of the behavioural ones. They need no conversion into another form
- They are not all of the requirements: perhaps a third. They do not hold external interfaces, data formats, business rules, performance targets, or the design of the user interface
- In the requirements outline of the book, the use cases are chapter 3 of 6
  1. Purpose and scope
  2. Terms and glossary
  3. Use cases
  4. Technology to be used
  5. Other requirements, among them business rules and performance
  6. Human backup, legal, political, and organizational issues
- Hub and spoke: the use cases are the hub that the other requirements connect to. The spokes are performance, UI requirements, I/O formats and protocols, data formats, and business rules
- Data is described at three levels of precision, and only the first goes into a step
  1. A nickname, such as "name and address"
  2. The fields behind the nickname
  3. Field types, lengths, and validations
- Later in the project, the use cases feed planning, task or feature lists, design, UI design, and test cases

## What was checked

- Read in the sources above: the definition, both models, the actors, the template, the goal levels, the scope, the formats, the stages of precision, the requirements outline, the glossary, and the writing process
- Taken from the table of contents only, because the draft is abridged: the step guidelines, and what the use cases feed later in the project
- The written-out format: the book's own examples were read in chapter 1 of the draft and chapter 3 of the sample pages. Its chapter on extensions is abridged in the draft, so `*a` and the range of steps are taken from Larman's chapter and were not seen in Cockburn's own text
