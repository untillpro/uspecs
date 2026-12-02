# Adzic, Specification by Example

Specification by Example: How Successful Teams Deliver the Right Software (Manning, 2011) describes how teams turn requirements into executable tests: from a goal to examples, from examples to a specification in Given-When-Then form, which is the form of Gherkin, and from there to documentation that stays true. Gojko Adzic interviewed 30 teams that implemented around 50 projects, and wrote down the practices they share. The book is the main source for the term "living documentation".

Refs:

- [Sample from the publisher: brief contents and chapter 1](https://manning-content.s3.amazonaws.com/download/0/e31349c-e7f9-457d-834d-3a29e71e9136/adzic_ch01.pdf)
- [Table of contents at the publisher, chapters 1 to 4](https://livebook.manning.com/book/specification-by-example/table-of-contents)
- [The author's page of the book](https://gojko.net/books/specification-by-example/)
- [InfoQ: interview with the author, and a reviewer's notes on every chapter](https://www.infoq.com/articles/specification-by-example-book)
- [The author on specifications and scripts](https://gojko.net/2011/05/10/a-fresh-perspective-on-the-specificationscript-problem/)
- [Specification by example, Wikipedia](https://en.wikipedia.org/wiki/Specification_by_example)

## Concepts

What the approach is, and the words it uses.

### What Specification by Example is

- "A set of process patterns that helps teams build the right software product"
- Building the product right and building the right product are two different things, and a team needs both. Technical practices cover the first; this approach covers the second
- A team writes just enough documentation, just in time: a specification is detailed only when the team is ready to implement the item
- What the approach has to provide
  - All stakeholders and team members understand in the same way what needs to be delivered
  - Precise specifications, so that ambiguities and gaps do not cause rework
  - An objective way to measure when a piece of work is complete
  - Documentation that makes change easier
- The benefits that most of the teams reported
  - Changes are implemented more efficiently, because the living documentation shows what a change will affect
  - Higher product quality
  - Less rework
  - Better alignment of analysis, development, and testing
- It works best with short iterations, as in Scrum and XP, or with flow, as in Kanban
- Other names for the same practices are acceptance test-driven development, example-driven development, and executable requirements. They are applied in particular within behaviour-driven development. The author chose this name as "the one with the least amount of negative baggage". Martin Fowler coined it in 2004

### Terms

The steps of the book's worked example give the chain from a goal to the documentation:

- **Business goal**: why something is needed
- **Scope**: what the team suggests to build to reach the goal
- **Key examples**: realistic cases that illustrate the expected behaviour
- **Specification with examples**: the examples refined into a text that is at once a specification and a business-oriented functional test
- **Executable specification**: "an automated specification with examples, still in a human-readable form and easily accessible to all team members"
- **Living documentation**: the complete set of specifications with examples; "a relevant and reliable description of the functionality that's automatically updated with the programming language code". It is "the end-product of Specification by Example"

The consequence: tests are specifications, and specifications are tests. The examples are a single source of truth about a change, from all perspectives.

## The seven process patterns

From a goal to documentation that stays true. The patterns are "recurring elements used by different teams", not design patterns in the strict sense.

### Deriving scope from goals

- Scope implies a solution. The business states the goal, and the team suggests the scope that meets it
- People say what they think they need. Asking why finds the goal behind it; knowing why something is needed, and who needs it, is crucial to judging a suggested solution
- Start from the outputs of the system: ask why each is needed and how the software can provide it
- Have the developers write the "I want" part of a user story
- When the team has no control of the scope: ask how something would be useful, ask for an alternative solution, do not look only at the lowest level, and deliver complete features

### Specifying collaboratively

- The forms that teams use
  - Workshops of the whole team
  - Smaller workshops, the "three amigos": a developer, a tester, and a business analyst
  - A developer and an analyst writing tests as a pair
  - Developers reviewing the tests before an iteration
  - Informal conversations
- Preparing: hold introductory meetings, involve the stakeholders, have developers and testers review the stories early, and prepare only basic examples. Too much preparation hinders the discussion
- Business analysts are part of the delivery team, not representatives of the customer

### Illustrating using examples

- An example should be
  - **Precise**: a concrete case, with no yes-or-no answers
  - **Complete**: experiment with combinations of data, and look for another way to check the result
  - **Realistic**: use real data, and get examples from customers
  - **Easy to understand**: do not explore every combination, and look for implied concepts
- Too many examples, or very complicated ones, are a sign to raise the level of abstraction
- Trying to design black-box test cases against requirements is one of the best ways to check that they are complete
- Non-functional requirements can be illustrated too: precise performance requirements, low-fidelity prototypes for a user interface, a checklist for discussions, and a reference example for what is hard to quantify

### Refining the specification

Raw examples become a specification. A good specification is:

- **Precise and testable**
- **Not a script and not a flow**: it says what the system should do, not how. A script is "a series of steps that explain how something is done"; a specification is "a more direct explanation of what a system needs to do"
- **About business functionality, not software design**: it is not tightly coupled with the code, does not work around technical difficulties, and is not trapped in details of the user interface
- **Self-explanatory**: a descriptive title and a short paragraph that states the goal; others can understand it; it is not over-specified; it starts with basic examples and is expanded
- **Focused**: it uses the Given-When-Then form, and does not set up every dependency explicitly. Defaults belong in the automation layer, but the specification should not always rely on them
- **In the domain language**: the team defines a ubiquitous language and uses it

### Automating validation without changing specifications

- The specification stays as it was written, and an automation layer connects it to the system. Rewriting it as a technical script risks losing things in the translation
- Starting: try the tools on a small sample project, plan the automation upfront, do not postpone or delegate it, do not automate existing manual scripts, and gain trust with tests through the user interface
- The automation layer
  - Its code is not second-grade code
  - It describes the validation process
  - It does not replicate business logic
  - It automates along the boundaries of the system
  - It does not check business logic through the user interface
- User interfaces: specify the interaction at a higher level, such as "logging in" and not the filling in of the login page; check only user interface functionality with user interface specifications; avoid record and playback; set up the context in a database
- Test data: avoid prepopulated data, except reference data; pull prototypes from the database

### Validating frequently

Continuous integration run with executable specifications gives continuous validation.

- Making it reliable: find the most annoying thing and fix it, then repeat; identify unstable tests; set up a dedicated validation environment; deploy automatically; use test doubles for external systems; validate in several stages; execute tests in transactions; wait for events, not for elapsed time; do not use a specification as an end-to-end validation
- Making it faster: introduce business time; break long tests into smaller modules; separate quick tests from slow ones; keep the overnight tests stable; create a pack for the current iteration; run tests in parallel
- Failing tests that cannot be fixed now: keep them in a pack of known regression failures, and check automatically which tests are disabled

### Evolving a documentation system

- Living documentation is a product of its own, with its own customers and stakeholders
- **Easy to understand**: avoid long specifications; avoid many small ones for a single feature; look for higher-level concepts; keep technical automation concepts out
- **Consistent**: evolve a ubiquitous language, use personas, collaborate on defining the language, and document the building blocks
- **Organized for easy access**: by stories, by functional areas, along the navigation routes of the user interface, or along business processes. Specifications are referred to by tags, not by URLs

## Adoption

How a team starts, and what to watch.

### Starting

- Ways to begin changing the process
  - As part of a wider process change, on a greenfield project
  - By a focus on improving quality
  - With functional test automation, on an existing project
  - By introducing a tool for executable specifications, when testers own the test automation
  - With test-driven development as a stepping stone, when developers understand it well
- Changing the culture: avoid agile terminology; get management support; present the approach as a better way to do acceptance testing; do not make automation the end goal; do not focus on a tool; track who runs the automated tests; hire someone who has done it before

### Sign-off and traceability

- Keep the executable specifications in a version control system
- Get sign-off on the living documentation
- Get sign-off on the scope, not on the specifications
- Get sign-off on "slimmed down use cases"
- Introduce use case realizations

### Warning signs

- Tests that change frequently
- Boomerangs: items that come back after they were done
- Test slippage
- Just-in-case code
- Shotgun surgery: one change that needs edits in many places

### Case studies

Part 3 of the book describes six teams: uSwitch, RainStor, Iowa Student Loan, Sabre Airline Solutions, ePlan Services, and Songkick.

## What was checked

- Read, in the publisher's sample: chapter 1, "Key benefits", and the brief contents with all chapter titles
- Read, in the publisher's online table of contents: the section titles of chapters 2 to 4, among them the seven patterns and the steps of the worked example
- Not read: chapters 5 to 11, one per pattern. Their practices are taken from the chapter-by-chapter notes of a reviewer, Craig Smith, which InfoQ reproduces. The practices under "Adoption" come from the same notes, except the ways to begin changing the process
- The definitions come from chapter 1, from the author's key ideas as InfoQ quotes them, and from Wikipedia
- Written from memory, because no source that was read explains them: the one-line meanings of "business goal", "scope", and "key examples", and of the warning signs "boomerangs" and "shotgun surgery"
- The book names Given-When-Then, not Gherkin; the word "Gherkin" was not found in the sources that were read. By InfoQ's account the book "does not delve deeply into the available tools"
