# Frost, Atomic Design

Atomic Design (2016) by Brad Frost, a web designer and developer, is a book about building user interfaces as systems of reusable parts instead of as sets of pages. Its main idea is a method of five stages, atoms, molecules, organisms, templates, and pages, that are worked on together: the parts are built while the final screens are built, and the screens, filled with real content, test the parts. The rest of the book is about the pattern library that holds the parts, the workflow that produces it, and how to keep it alive. Frost first described the method in a blog post in 2013. Pattern Lab, the open source tool for it that the book uses, was then maintained by Frost, Dave Olsen, and Brian Muenzenmeyer. The whole book is free to read online.

Refs:

- [Chapter 1, Designing Systems](https://atomicdesign.bradfrost.com/chapter-1/)
- [Chapter 2, Atomic Design Methodology](https://atomicdesign.bradfrost.com/chapter-2/)
- [Chapter 3, Tools of the Trade](https://atomicdesign.bradfrost.com/chapter-3/)
- [Chapter 4, The Atomic Workflow](https://atomicdesign.bradfrost.com/chapter-4/)
- [Chapter 5, Maintaining Design Systems](https://atomicdesign.bradfrost.com/chapter-5/)
- [Table of contents of the online edition](https://atomicdesign.bradfrost.com/table-of-contents/)
- [Atomic Design, the blog post of June 2013](https://bradfrost.com/blog/post/atomic-web-design/) -- the first statement of the method
- [The Part and The Whole, blog post of December 2013](https://bradfrost.com/blog/post/the-part-and-the-whole/)
- [Making sense of atomic design: molecules and organisms, link post of November 2015](https://bradfrost.com/blog/link/making-sense-of-atomic-design-molecules-and-organisms/) -- Frost's rule of thumb for the line between the two
- [Where Atomic Design Fell Short, link post of March 2015](https://bradfrost.com/links/post/where-atomic-design-fell-short/) -- Frost on the names of the stages

## Concepts

What the book is about, and the words it uses.

### Systems, not pages

- The book opens with a quote from Stephen Hay: "We're not designing pages, we're designing systems of components."
- The page is a misleading unit of work: "a project's level of effort is much better determined by the functionality and components contained within those pages, rather than on the quantity of pages themselves". A university website of 30,000 pages "may consist of three content types and two overarching layouts"
- The question behind the method: "What is an interface made of? What are our Lego bricks?"
- UI frameworks such as Bootstrap are "insanely popular design systems that provide well-tested components". Their costs: every site looks alike, unused code is downloaded, custom needs fight the framework, and the team takes over someone else's names. The answer is not to drop the idea but to make one's own system, "tiny Bootstraps for every client" in Dave Rupert's words: "It's not just about using a design system, it's about creating your system."
- The method is not tied to the web: "atomic design applies to all user interfaces, not just web-based ones", and "atomic design has nothing to do with web-specific subjects like CSS or JavaScript architecture". Chapter 2 applies it to a screen of the Instagram app

### Design system, style guide, pattern library

- The book gives no definition of a design system in its own words. What it says about one:
  - "The cornerstones of good design systems are style guides, which document and organize design materials while providing guidelines, usage, and guardrails."
  - Nathan Curtis, quoted in chapter 5: "A style guide is an artifact of design process. A design system is a living, funded product with a roadmap & backlog, serving an ecosystem."
  - "the design system is what underpins our final products and pattern libraries"
  - "the final interface is one instantiation of its underlying design system"
- **Style guide** is the umbrella term. There are "many flavors of style guides, including documentation for brand identity, writing, voice and tone, code, design language, and user interface patterns"
  - **Brand identity** guidelines "define the assets and materials that make a company unique": logos, typography, color palettes, messaging, and collateral
  - **Design language** style guides "articulate a general design direction, philosophy, and approach to specific projects or products". The example is Google's material design. A design language changes more often than a brand
  - **Voice and tone** guidelines articulate "how the company's voice and tone should shift across a variety of scenarios"
  - **Writing** style guides "provide every author some guidelines and guardrails for contributing content"
  - **Code** style guides "provide conventions, patterns, and examples for how teams should approach their code"
  - **Pattern libraries**, "also known as front-end style guides, UI libraries, or component libraries". The rest of the book is about them
- **Pattern library**: "the pattern library, which serves as a centralized hub of all the UI components that comprise your user interface" (chapter 3)
- In the rest of the book "style guide" and "pattern library" are used almost interchangeably for the library of UI patterns. Chapter 5 advises to "Make it bigger": house brand, voice and tone, code, design principles, and writing guidelines in the same hub as the patterns
- **Pattern**, **UI pattern**, and **component** are used for the reusable parts at every stage; the book does not tell them apart
- Chapter 4 names two kinds of pattern: **display patterns**, such as a "featured island" or a card, and the **content patterns** they display. A spreadsheet can "articulate which display patterns should be included in a given template, and what content patterns they'll contain"

### What a pattern library is for

The benefits, as chapter 3 lists them:

- "They promote consistency and cohesion across the entire experience."
- "They speed up your team's workflow, saving time and money."
- "They establish a more collaborative workflow between all disciplines involved in a project."
- "They establish a shared vocabulary between everyone in an organization, including outside vendors."
- "They provide helpful documentation to help educate stakeholders, colleagues, and even third parties."
- "They make cross-browser/device, performance, and accessibility testing easier."
- "They serve as a future-friendly foundation for teams to modify, extend, and improve on over time."

The problems that chapter 1 sees in existing style guides:

- They are hard to sell to a short-term mindset, and take time to make
- "Pattern libraries are often treated as auxiliary projects, rather than as the component parts of the final product", and are the first thing cut
- Without "a proper strategy in place for who will manage, maintain, and enforce them", they are abandoned
- They are taken for tools of designers or developers only
- **Lack of context**: "most pattern libraries out in the wild don't provide any hints as to when, how, and where their components get used. Without providing context, designers and developers don't know how global a particular pattern is, and as a result wouldn't know which pages of their app would need to be revisited, QA'd, and tested if changes were made."
- **No method**: "many pattern libraries are little more than loosely arranged sprays of modules". Atomic design is the answer to this

## The five stages

"Atomic design is a methodology composed of five distinct stages working together to create interface design systems in a more deliberate and hierarchical manner." The first three names come from chemistry, where atoms combine into molecules and molecules into organisms. At templates the analogy stops, to use "language that is more appropriate for our final output and makes more sense to our clients, bosses, and colleagues."

### Atoms

- "the atoms of our interfaces serve as the foundational building blocks that comprise all our user interfaces. These atoms include basic HTML elements like form labels, inputs, buttons, and others that can't be broken down any further without ceasing to be functional."
- "each interface atom has its own unique properties, such as the dimensions of a hero image, or the font size of a primary heading. These innate properties influence how each atom should be applied to the broader user interface system."
- "In the context of a pattern library, atoms demonstrate all your base styles at a glance". But "interface atoms don't exist in a vacuum and only really come to life with application"
- The blog post of 2013 counted more as atoms: "Atoms can also include more abstract elements like color palettes, fonts and even more invisible aspects of an interface like animations." The book does not repeat this sentence

### Molecules

- "In interfaces, molecules are relatively simple groups of UI elements functioning together as a unit."
- Example: "a form label, search input, and button can join together to create a search form molecule". Combined, the atoms "suddenly have purpose": the label defines the input, and the button submits the form. "The result is a simple, portable, reusable component that can be dropped in anywhere search functionality is needed."
- Molecules follow the single responsibility principle, "do one thing and do it well": "creating simple UI molecules makes testing easier, encourages reusability, and promotes consistency throughout the interface."

### Organisms

- "Organisms are relatively complex UI components composed of groups of molecules and/or atoms and/or other organisms. These organisms form distinct sections of an interface."
- Example: "This header organism is composed of a search form molecule, logo atom, and primary navigation molecule." The header "forms a standalone section of an interface"
- An organism can hold different molecules, like the header, or "the same molecule repeated over and over again", like a product grid. "The product grid organism can be employed anywhere a group of products needs to be displayed, from category listings to search results to related products."
- "Organisms demonstrate those smaller, simpler components in action and serve as distinct patterns that can be used again and again."

### Templates

- "Templates are page-level objects that place components into a layout and articulate the design's underlying content structure."
- A template shows the components working together, "to prove the parts add up to a well-functioning whole"
- "Another important characteristic of templates is that they focus on the page's underlying content structure rather than the page's final content." The template states properties of the content, "like image sizes and character lengths for headings and text passages"
- Mark Boulton, quoted: "You can create good experiences without knowing the content. What you can't do is create good experiences without knowing your content structure. What is your content made from, not what your content is."
- By defining a page's skeleton, the system can "account for a variety of dynamic content, all while providing needed guardrails for the types of content that populate certain design patterns"

### Pages

- "Pages are specific instances of templates that show what a UI looks like with real representative content in place."
- "The page stage replaces placeholder content with real representative content to bring the design system to life."
- "The page stage is the most concrete stage of atomic design": it is "what users will see and interact with" and "what your stakeholders will sign off"
- Pages test the system: "It is at the page stage that we're able to take a look at how all those patterns hold up when real content is applied to the design system." If they do not hold up, "we can loop back and modify our molecules, organisms, and templates to better address our content's needs."
- "Pages also provide a place to articulate variations in templates". The book's examples:
  - One user has one item in the shopping cart, another has ten
  - A dashboard shows recent activity, but not to first-time users
  - One headline is 40 characters long, another 340
  - Administrators see more buttons and options than other users
- "In all of these examples, the underlying templates are the same, but the user interfaces change to reflect the dynamic nature of the content."

### Templates and pages: structure and content

- "While there is a clean separation between the content structure skeleton (templates) and the final content (pages), atomic design recognizes the two very much influence each other."
- The book's example is a list of the same person block molecule, once as a skeleton and once with real names: "If a person's name were to wrap onto five lines within the pattern, we would need to address that broken behavior at a more atomic level."
- Mark Boulton, quoted: "It's not 'content then design', or 'content or design'. It's 'content and design'."
- In Pattern Lab the two stand side by side: "The template articulates the content structure of the design system, while the page shows what the system looks like with real content displayed by it."

### The stages in a nutshell

The book's own summary:

- "Atoms are UI elements that can't be broken down any further and serve as the elemental building blocks of an interface."
- "Molecules are collections of atoms that form relatively simple UI components."
- "Organisms are relatively complex components that form discrete sections of an interface."
- "Templates place components within a layout and demonstrate the design's underlying content structure."
- "Pages apply real content to templates and articulate variations to demonstrate the final UI and test the resilience of the design system."

### Not a sequence, and not fixed boundaries

- "Atomic design is not a linear process, but rather a mental model to help us think of our user interfaces as both a cohesive whole and a collection of parts at the same time."
- "don't interpret the five stages of atomic design as 'Step 1: atoms; Step 2: molecules; Step 3: organisms; Step 4: templates; Step 5: pages.' Instead, think of the stages of atomic design as a mental model that allows us to concurrently create final UIs and their underlying design systems."
- The part and the whole: "The parts of our designs influence the whole, and the whole influences the parts." Atomic design gives "the ability to quickly shift between abstract and concrete", like a painter who steps back from the canvas
- The boundaries are relative, not sharp:
  - Molecules are "relatively simple", organisms "relatively complex". The blog post of 2013: "While molecules can be complex, as a rule of thumb they are relatively simple combinations of atoms built for reuse."
  - An organism can contain atoms and other organisms directly, not only molecules. The book's homepage template includes molecules as well as organisms
  - In 2015 Frost acknowledged "the challenges around determining whether to define a component as a molecule or organism", and gave a rule of thumb: "if you break a component down and get basic tags (such as an image, heading, paragraph, button, etc), it's a molecule. If you break the component down and get smaller components (social share lists, cards, media object, etc) it's an organism."
- The names are not fixed either. "naming things is hard and imperfect". A team at GE renamed the stages "Principles", "Basics", "Components", "Templates", "Features", and "Applications"; "Do these labels make sense to you? It doesn't matter." The folders of Pattern Lab can be renamed as well. "atomic design is not rigid dogma. Ultimately, whatever taxonomy you choose to work with should help you and your organization communicate more effectively"
- Why the chemistry names still: "The issue with terms like components and modules is that a sense of hierarchy can't be deduced from the names alone."
- The same holds for the work itself: "Turning explorations into finished patterns is a blurry, imperfect process."

## Pattern libraries

How a pattern library is built and what it shows, through Pattern Lab. The chapter says its point is "the characteristics of well-constructed pattern libraries, not sell any one specific tool".

### Pattern Lab

- Pattern Lab is "a static site generator tool for building atomic design systems", "a pattern documentation and annotation tool", and "a pattern starter kit"
- It is not "a UI framework like Bootstrap or Foundation", not "language-, library-, or style-dependent", and not "a replacement for a content management system"
- It "compiles those patterns into a functional front-end UI inside a pattern library shell"
- Patterns nest like Russian dolls: "the smallest patterns (atoms) are included inside bigger patterns (molecules), which are included in even bigger patterns (organisms), which are in turn included in even bigger patterns (templates)."
- A pattern is written once and included by name, so "you can make a change to a pattern, and anywhere that pattern is employed will magically update with those changes"
- A template includes patterns and can give each placed instance a name of its own: the factoid organism is placed as `factoid-advertising`. "By giving the pattern instance a unique name, we can latch on to it and dynamically replace the content of the pattern."

### Real content and placeholders

- Placeholders have a job: "It's important to articulate the underlying content structure of UI patterns within the context of a pattern library. That's why we've been looking at dimension-displaying grayscale images and placeholder text containing character limits."
- But they are not enough: "grayscale images and Lorem ipsum text are not what users interact with on your actual site. We need a way to replace our dummy content with real representative content to ensure our UI patterns match the reality of the content that lives inside them."
- How: default placeholder data is defined once, in JSON, and each page overrides it with its own content. On the book's homepage the hero headline "Lorem Ipsum" becomes "Moving People", and a grayscale "for-placement-only (FPO)" image becomes a real photograph
- Variations: designers working with static tools "have had a tendency to only design best-case scenarios". Instead, "we need to concurrently account for the best situations and the worst". The book asks: what if the user has no profile picture, has 87 items in the cart, or the title has 400 characters?
- Pattern Lab's **pseudo-patterns** state a variation by changing data only. A dashboard for administrators inherits all the data of the dashboard and adds one flag, and the flag shows the edit and delete buttons. "You can extend this technique to dramatically alter the entire UI ... just by changing a single variable."
- What designing with data gives:
  - "Creates a clear separation between structure and content"
  - "Establishes an ad hoc CMS"
  - A blueprint for back-end developers, who "understand which bits are static and dynamic"
  - Writers and other non-developers can change the content without touching the patterns
- When naming patterns, the opposite helps: "we've blurred out the content residing inside a pattern so everyone can focus on the pattern's structure rather than the content that lives inside it."
- Static comps cannot show dynamic data, such as "variable character lengths, image sizes, and other dynamic content", so "they should be treated merely as hypotheses rather than set-in-stone specifications"

### How a pattern is documented

The book gives no fixed list of fields. What it says a pattern's entry holds:

- **A name**: a description file "corresponds to the name of a pattern (e.g. pattern-name.md)". Names should be agnostic of context and content: "carousel", not "homepage carousel", and "card", not "product card"; "The more agnostic pattern names are, the more versatile and reusable they become."
- **A description**: "Effective pattern libraries carve out a space to define and describe UI components, articulating considerations ranging from accessibility to performance to aesthetics and beyond." The documentation sits "right alongside the living pattern examples, which helps teams communicate definitions, usage, examples, outside resources, and more."
- **Insights of every discipline**: "A UI's documentation should contain insights from every discipline involved in creating it", baked "into the living, breathing design system". Chapter 5 shows this with a homepage carousel, where business owners, copywriters, art directors, UX designers, front-end and back-end developers all have a stake
- **Annotations**, attached to any element of the living UI: "each annotated element receives a number which, when clicked, jumps you to the corresponding annotation. This allows teams to view pattern considerations within the context of the full UI."
- **The living example** at every width: "we can view our UIs and their underlying patterns across the entire resolution spectrum"
- **Code**: "both a pattern's underlying HTML and the template code used to generate the HTML", or, in a library synced with production, only the code to include the pattern
- **Variations** and states: "pattern variations, such as active or disabled tabs". Chapter 4 names "pattern states (like button hover, active, and disabled states)"
- **Usage in context** (chapter 5, "Make it contextual"): "you need to demonstrate context for design system users to understand how and where to properly use them", for example with screenshots or videos of the component in an application
- **Lineage**: "Pattern Lab can display what patterns make up any given component, and also show where those patterns are employed in the design system."
  - The book's example: a molecule `media-block` contains `atoms-square` and `molecules-button-bar`, and is used in the organism `media-block-list`
  - Its use: before a change, "we'd immediately know which patterns and templates would need to be retested and QA'd to ensure nothing breaks with the changes". It "also helps point out redundant and underused patterns"
  - Chapter 5 calls it "a sort of pattern paper trail", and sums up: "Make it contextual by demonstrating what patterns make up a particular pattern and showing where each pattern is used."

The checklist that closes chapter 3, "qualities and features of effective pattern libraries":

- "Providing pattern descriptions and annotations."
- "Showcasing the relevant pattern HTML, templating, CSS, and/or JavaScript code."
- "Viewing patterns across the entire resolution spectrum."
- "The ability to showcase pattern variations, such as active or disabled tabs."
- "The ability to dynamically add real representative content into the patterns' structures."
- "Providing contextual information, like which patterns make up a particular component, as well as where that component is used."

### Patterns and the product's screens

- The screens are made of the patterns: templates place components into a layout, and pages are instances of templates. "The approach allows teams to build a final UI while simultaneously creating the underlying UI design system."
- Over a project the balance shifts to the patterns: "as each pattern becomes more fully baked, any template that includes the pattern will become more fully baked as well", "until eventually creating a new template mostly involves stitching together existing patterns"
- Screens are planned in patterns before any look is set: lo-fi sketches "establish what appears on a particular screen and in what general order", and a spreadsheet records each pattern's "relative hierarchy and the role it plays on the screen". The questions: "What content and display patterns go on this page? And in what general order?"
- A pattern is named apart from the screen where it was found, and the library then links it back to its screens through lineage and usage
- The system and the applications feed each other. "Broken behavior and opportunities to enhance the UI will often be realized at the application level, but those changes should often be acted on at the system level." Jina Bolton, quoted: "The Design System informs our Product Design. Our Product Design informs the Design System."
- The "holy grail" is "an environment where the pattern library and live applications are perfectly in sync": a change to a pattern shows "in both the pattern library and anywhere the pattern is included in production"
- One library can serve several platforms: Intuit's Harmony shows each pattern for web, iOS, and Android, to keep the system consistent "but also document pattern divergences when they occur"

## Workflow

How a design system is started, and how the team works on it.

### The interface inventory

- "An interface inventory is a comprehensive collection of the bits and pieces that make up your user interface." It is like a content inventory, "only instead of sifting through and categorizing content, you're taking stock of and categorizing all the components that make up your user interface."
- It is made of screenshots: it "requires screenshotting and loosely categorizing all the unique components that make up your user interfaces". The aim is "one instance of each unique UI pattern", not every instance
- The steps:
  1. Round up the troops: "representatives from all disciplines responsible for the success of the site should be in a room together"
  2. Prepare for screenshotting: everyone uses the same tool, such as a shared slide deck
  3. Screenshot exercise: each participant takes a category, for 30 to 90 minutes. "Any piece of UI that is or could be managed by your organization should be documented."
  4. Present findings: each category is shown to the group, which starts the talk about names. "It's fascinating to hear the inconsistent names designers, developers, product owners, and other stakeholders all have for the same UI pattern."
  5. Regroup and establish next steps: "Which patterns should stay, which should go, and which can be merged together?" "What pattern names should we settle on?" "What are the next steps to translate the interface inventory into a living pattern library?"
- The categories to start with, which "aren't set in stone": global elements, navigation, image types, icons, forms, buttons, headings, blocks, lists, interactive components, media, third-party components, advertising, messaging, colors, and animation
- The benefits:
  - It "rounds up all the unique patterns that make up your UI", and shows their inconsistencies side by side. "You don't need to be a designer to recognize that having 37 unique button styles probably isn't a good idea."
  - It gets the organization to buy in
  - It establishes the scope of work, pattern by pattern
  - It "is an important first step for setting up a comprehensive pattern library", and starts the shared vocabulary
- Chapter 5 adds that the inventory "helps remove patterns from the context of the page where they normally reside", so their names are not tied to that context

### Working on the system

- Not a waterfall: disciplines work in parallel, in "a blurrier, more collaborative process". Front-end development is treated "as a core part of the design process"
- Direction comes first, at low fidelity: lo-fi sketches of content and display patterns; a "20-second gut test" of other websites for aesthetic values; style tiles of color, type, and texture; and "element collages, which are collections of UI component design explorations"
- Developers start on day one, as a "prep chef": "Set up shell templates and write basic markup for patterns you anticipate using."
- Fidelity grows in loops, like a sculpture. A pattern is designed in the context of the templates that include it: "while we were focusing on designing one specific pattern, we were simultaneously taking into account the context of where that pattern would be employed."
- Full comps come late, to show the system in context. Then the design moves to the browser and stays there: "Once the designs are in the browser, they should stay in the browser."

## Maintenance

How a design system lasts, from chapter 5.

- A system is a product, not a project. Nathan Curtis, quoted: "A system isn't a project with an end, it's the origin story of a living and evolving product that'll serve other products."
- A library that falls behind is dead: "Once the pattern library ceases to reflect the current state of the products it serves, it becomes obsolete."
- The "design system first" mentality: a change found in one application is weighed against the whole system, which adds "friendly friction"
- **Design system makers** "are the ones who create, maintain, and govern the system"; **design system users** "are the teams across the organization who will take the system and employ its interface patterns to specific applications"
- A governance plan answers questions such as: what happens when a pattern does not fit an application, how new patterns are requested and old ones retired, who approves changes, who keeps the documentation up to date, how changes reach live applications, and how people learn about them
- Changes to patterns are of three kinds: modification, addition, and removal. On additions: "assume a one-off until a different team encounters a similar use case"
- Change is communicated with change logs, a roadmap, success stories, and tips, kept next to the style guide
- The book's own summary of what makes a system last:
  - "Make it official by allocating real time, money, and resources to your design system."
  - "Make it adaptable by counting on change and establishing a clear governance plan."
  - "Make it maintainable by seeking the holy grail and making it easy to deploy and communicate changes to the design system."
  - "Make it cross-disciplinary by making your pattern library a watering hole the entire organization can gather around."
  - "Make it approachable by making an attractive, easy-to-use style guide with helpful accompanying documentation."
  - "Make it visible by communicating change, evangelizing the design system, and making it public."
  - "Make it bigger by including brand, voice and tone, code, design principles, and writing guidelines."
  - "Make it agnostic by naming patterns according to their structure rather than their context or content."
  - "Make it contextual by demonstrating what patterns make up a particular pattern and showing where each pattern is used."
  - "Make it last by laying a solid foundation with which to build on for years to come."

## What was checked

- Read in full, in the online edition: chapters 1 to 5 and the table of contents. Not read: the foreword by Josh Clark and Dan Mall, the acknowledgements, the resources, and the page about the author. The printed edition was not compared with the online one
- Read: the four blog pages in the Refs. The two of 2015 are short link posts, in which Frost comments on articles by others; those articles were not read
- The quotes are exact, with three changes: curly quotation marks and apostrophes are written straight, quotation marks inside a quote are written as single ones, and quotes are cut where the source has a dash. The online edition's captions of figures are taken as text of the book
- The book has no definition of a design system in the author's own words; the statements under "Design system, style guide, pattern library" are all it gives
- The book does not say in so many words that the boundaries between the stages are fuzzy. What it does say is under "Not a sequence, and not fixed boundaries": the relative definitions, not a linear process, not rigid dogma, and names that each team may change. The plain statement of the difficulty between molecules and organisms is in the link post of 2015
- The term "design token" does not occur in the five chapters. The online edition now advertises a separate course on design tokens, which was not read
- Pattern Lab is described as the book describes it in 2016; its current documentation was not read
