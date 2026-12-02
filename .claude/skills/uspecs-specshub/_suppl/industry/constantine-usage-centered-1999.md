# Constantine and Lockwood, Software for Use

Software for Use: A Practical Guide to the Models and Methods of Usage-Centered Design (Addison-Wesley, 1999) by Larry Constantine and Lucy Lockwood is the main reference of usage-centered design, a model-driven method for designing user interfaces. Its main idea is that a user interface is derived from a few abstract models, not found by trial and error: the roles users play, the tasks of those roles written as essential use cases, and the contents of the interface, grouped into interaction contexts that a navigation map connects. In the words of a later paper, "user interface designs derive directly and systematically from a series of core models". The book itself was not read: this note is read from the papers in which the authors restate and refine its models, from 1998 to 2006, from the FAQ of their site, from the table of contents of the book, and from Wikipedia.

Refs:

- [Constantine, Canonical Abstract Prototypes for Abstract Visual and Interaction Design, preprint of the DSV-IS 2003 paper](https://web.archive.org/web/20040329002054/http://www.foruse.com/articles/abstract.pdf) -- the site of the authors, foruse.com, is gone; all its papers are read from the Internet Archive
- [Constantine and Lockwood, Usage-Centered Engineering for Web Applications, the unabridged draft of the IEEE Software article of 2002](https://web.archive.org/web/20030403055044/http://foruse.com/articles/webapplications.pdf) -- the navigation architecture and the visual and interaction scheme
- [Constantine, Windl, Noble, and Lockwood, From Abstraction to Realization in User Interface Designs: Abstract Prototypes Based on Canonical Abstract Components, working paper, 2000](https://web.archive.org/web/20030407164001/http://foruse.com/articles/canonical.pdf) -- the first canonical abstract components, with a glossary
- [Constantine and Lockwood, Structure and Style in Use Cases for User Interface Design, 2001](https://web.archive.org/web/20030614201903/http://www.foruse.com/articles/structurestyle2.pdf) -- a reprint of their chapter in van Harmelen (ed.), Object Modeling and User Interface Design
- [Constantine, Rapid Abstract Prototyping, 1998, revised 2002](https://web.archive.org/web/20030406230336/http://foruse.com/articles/abstractprototypes.pdf) -- content models on paper, and the notation of the navigation map
- [Constantine, Biddle, and Noble, Usage-Centered Design and Software Engineering: Models for Integration, 2003](https://web.archive.org/web/20050226074409/http://www.foruse.com/articles/models.pdf) -- how the models link to use cases, the domain model, and the object design
- [Constantine, Process Agility and Software Usability: Toward Lightweight Usage-Centered Design, 2002](https://web.archive.org/web/20030407055852/http://foruse.com/articles/agiledesign.pdf)
- [Constantine, Users, Roles, and Personas, preprint, 2006](https://web.archive.org/web/20061128060859/http://www.foruse.com/articles/rolespersonas.pdf)
- [Constantine, Activity Modeling: Toward a Pragmatic Integration of Activity Theory with Usage-Centered Design, draft, 2006](https://web.archive.org/web/20070108123421/http://www.foruse.com/articles/activitymodeling.pdf)
- [Frequently Asked Questions About Usage-Centered Design, forUse, 2002](https://web.archive.org/web/20020514111046/http://foruse.com/questions/index.htm) -- short definitions of most terms
- [The table of contents of the book, InformIT](https://www.informit.com/store/software-for-use-a-practical-guide-to-the-models-and-9780201924787)
- [Usage-centered design, Wikipedia](https://en.wikipedia.org/wiki/Usage-centered_design) -- a stub of three paragraphs, which adds nothing to the papers
- [Karner and Droschl, Usage-Centered Interface Design for Knowledge Management Software, J.UCS, 2002](https://www.jucs.org/jucs_8_6/usage_centered_interface_design/Karner_H.pdf) -- a case study by others who applied the method

## The method

What usage-centered design is, and which models it uses.

### Usage-centered design

- It is "a systematic process using abstract models to design the smallest, simplest system that fully and directly supports all the tasks users need to accomplish"
- The center of attention is usage, not users: "the tasks intended by users and how these are accomplished". Against user-centered design, it is driven by models instead of user input, involves users selectively, and designs by modeling instead of by iterative prototyping
- The chain of derivation: "The final presentation and interaction designs are based directly on models of interface contents, which derive in a straightforward fashion from models of user tasks, which are based in turn on models of the roles users play in relation to the planned system"
- The chain is logical, not an order of work: "In practice, however, the role model, task model, and content models are built more or less concurrently"
- It is "an 'outside-in' approach in which the internal system design is devised to support the user interface, which supports external user needs"
- A user interface prototype "is really a part of the solution description rather than the problem definition". The authors fault the Unified Process for making user interface prototyping part of the requirements process
- Interface design covers three areas, which "interact strongly and are ultimately inseparable"
  - **Architecture**: "the overall and large-scale organization of the interface, that is, the way in which the interface as a whole is partitioned into distinct and recognizable regions or parts, how these parts are related and interconnected, and how the user navigates among these parts"
  - **Presentation design**: how information is presented to users, such as the selection, layout, and appearance of visual elements
  - **Interaction design**: "the organization of discrete steps in processes, the selection or specification of gestures or idioms for interaction, the sequencing of actions, and workflow"

### The models

"Each of these three models consists of two parts: a collection of descriptions and a map of the relationships among those descriptions."

- **Role model**: the user roles, and a user role map
- **Task model**: the task cases, also called essential use cases, and a task case map, earlier called a use case map
- **Content model**: the contents of each interaction context, and a navigation map. Together they are the abstract prototype
- Built with the three, and linking them
  - **Domain model**: "a data or object model or even a simple glossary". The three core models "are constructed in terms of and interdependently with the domain model"
  - **Business rules model**: the rules, kept in one list and referred to from the use cases by name or identifier
  - **Operational model**: the environment and the operational context of use, in the book a set of profiles. Over time part of it moved into the role model, and in 2006 an activity model was added to tie the rest together
- Derived from them: the **visual and interaction design**, or implementation model: "the paper prototype and accompanying descriptions that specify the visual and interaction design for a user interface"
- System actors, other systems, are kept apart from users in roles. Their use cases can be written in concrete form from the start, as system use cases
- In the book, the role, task, and content models are part II, "Essential Models for Usability": chapter 4 on users and user roles, chapter 5 on essential use cases, and chapter 6, "Interface Architecture: Interface Contents and Navigation", with the sections "Workplaces", "Interface Contents", "The Context Navigation Map", and "Application"

## Roles and tasks

Who uses the system, and for what.

### User roles

- "A user role is a particular kind of relationship between some users and a system. In other words, roles are played by users. A role is an abstraction, a collection of characteristic needs, interests, expectations, and behaviors"
- The authors reject the UML phrase "an actor is a role": the actor plays the role, and the person who plays it is the role occupant or incumbent. One user can play many roles, and many users can play one role
- A role is described by three things
  - **Context**: the responsibilities of the role, and the work and environment in which it is played
  - **Characteristics**: typical patterns of interaction, behaviours, and attitudes within the role
  - **Criteria**: the special functions and the design objectives needed to support the role
- An example from the source: "Routine-Test-Running Role CONTEXT: Unsophisticated but trained operator runs predefined standard tests with limited modification (under supervision). CHARACTERISTICS: frequent, regular performance of relatively simple but crucial repetitive tasks. CRITERIA: simple, efficient, error-free operation."
- **User role map**: the relationships among roles. Roles may be similar in an unspecified way (affinity), one may specialize another, one may be composed of others, and one may depend on another, as when one role "must be occupied (played) before another one can be"
- **Focal roles**: a few roles, ranked highest by expected frequency and by business importance, that "serve as a central focus for the rest of the design process, but not to the exclusion of other user roles"
- **Role support matrix**: "Each row is a task case and each column is a user role." A cell says whether the task case supports the role, or how much it matters to it
- Roles shape the architecture: "all the parts of the interface that provide functions or information in support of a single role must form a closely interconnected set". Roles that one actor switches between must be supported by parts "within easy reach of each other"

### Task cases

- An essential use case is "a single, discrete, complete, meaningful, and well-defined task of interest to an external user in some specific role or roles in relationship to a system, comprising the user intentions and system responsibilities in the course of accomplishing that task, described in abstract, technology-free, implementation-independent terms using the language of the application domain and of external users in role"
- A shorter form, of 2006: "A task case represents a single, discrete user intention in interaction with a system that is complete and meaningful to a user in some role"
- Task case became the preferred term around 2000, when the authors revised their terms "for simplicity and economy of expression"; the glossary of 2000 defines it as "an essential use case [Constantine & Lockwood, 1999] supporting one or more user roles"
- "Essential" is meant in the sense of McMenamin and Palmer: abstract, simplified, and free of technology. A concrete use case "already assume[s] some particular user interface and interaction design", so it cannot drive the design of one
- The narrative has two columns, user intentions and system responsibilities. The split, taken from Wirfs-Brock, "highlights the system boundary--the user interface--and separates external from internal requirements"
- An intention is not a goal: "Goals are destinations, whereas intentions represent the journey, and it is the user's journey--the interaction--that is most directly related to the issues of interface and interaction design"
- Task case models "are more fine-grained than typical use case models for software engineering", which exposes small reusable tasks and the relationships among them
- The name is a present participle with a fully qualified object, such as "getting cash from ATM". The authors write names underlined and in lowercase, so that a name reads like a hyperlink
- **Cluster case**: a named collection of related use cases, such as "entering/modifying patient background information", as a shorthand in early modeling
- **Scenario**: "a composition of one or more enacted (instantiated) use cases expressed as an extended narrative", not a single thread through one use case as in UML
- For software engineering, task cases are later turned into concrete use cases, and the authors say the interface designers must write them

An example from the source:

```text
Running Standard Test
USER INTENTIONS                  SYSTEM RESPONSIBILITIES
                                 1. show available standard tests
2. pick test
3. optionally [modify test]
                                 4. show test configuration
5. confirm & start
                                 6. run test
                                 7. report results
```

### Structured essential use cases

For large projects the authors give a task case three sections:

- **Identification**: ID, Name, Contextual Purpose (the larger goal or working context), and Supported Roles
- **Relationships**: Specializes, Extends, Resembles, and Equivalents. Inclusions are not listed here, as they appear in the narrative
- **Process**: Preconditions, Asynchronous Extensions, User Intentions, System Responsibilities, Post-conditions, and Business Rules

Idioms within the narrative:

- `do` names an included task case: "optionally [do modifying test setup]"
- `optionally [...]` marks conditional interaction
- `in any order {...; ...}` marks partial ordering: "in any order {specify part number; specify quantity ordered}"
- A **synchronous extension** "is nothing more nor less than a conditional inclusion", visible in the base case at the point where it may happen
- An **asynchronous extension** can happen at any point, like an interrupt, and is listed as a prologue: "optionally at any point do {reporting fatal exception}"
- A step can refer to domain objects: "'test results' may be a defined term or object class, with 'print' as one of its methods"

### Task case map

- The relationships drawn in the map: specializes, uses or includes, extends (asynchronous only), may use or include (conditional inclusion), requires (inclusion as a precondition), equivalent, and resembles
- The map and its relationships "guide the designer in deciding what things to put together on the user interface and what things to separate"
- For many projects, "a clustering based on the likelihood of task cases being used together suffices"
- In 2006, activities were added above task cases: an activity is a "collection of actions or tasks undertaken for some purpose", and "All the tasks that constitute a given activity need to be supported through closely connected interaction contexts within the user interface"

## Interface architecture

The parts of the interface, and how the user moves among them.

### Interaction context

The same concept has had several names:

- 1998: "working spaces (or interaction contexts, as they are sometimes called)"
- 1999, the book: a section called "Workplaces" in chapter 6, read only as a title
- 2000: "view", defined in the glossary as an interaction context
- 2001 and later: "interaction context", noting that WISDOM and other methods call it a view

Definitions:

- "an interaction context; a portion of a user interface within which a user can interact with a system; for example, a screen, dialog box, window, or the like" -- the glossary of 2000, under "view"
- "the contexts within which users interact with the system" -- 2002
- Working spaces are "the various parts of the user interface that combine the tools and materials together into useful collections" -- 1998

An interaction context is not yet a screen or a window:

- "The working space could become an application window, a dialogue box, a child window, or even just one page in a tabbed dialogue, but we defer the choice until later. At this point the main issue is what spaces will contain what tools and materials"
- "Each interaction context becomes a page, screen, dialogue, or other part of the actual user interface. Abstract tools and materials become the various user interface controls and widgets"
- A panel or a page within a tabbed dialogue can be a context of its own, so a context does not have to fill a screen
- "The name we give to a working space usually reflects what users will do in that part of the user interface", such as "Recording Usability Problems"
- Too many contexts are a design defect: with visual development tools, "Forms, windows, or dialogue boxes are so easily created that interaction contexts can multiply like tribbles"

How contexts are found:

- "For each cluster of closely related task cases, an interaction context is provisionally defined"
- Task cases are clustered by "how likely tasks are to be performed together by users in role". "Each of these clusters represents a set of capabilities that need to be available together in the application--within the same page, form, or browser window or at least within a set of closely connected interaction contexts"
- A task case can fall in more than one cluster: "Create duplicate cards for tasks that fall in more than one cluster, but clearly identify them as 'copy cards'"
- One task case can also span several contexts. In the case study of Karner and Droschl, one use case "contained six intentions of the Call Center Agent which can be grouped into three interaction contexts"
- "whenever we see two working spaces with substantially the same contents, we consider combining them if it will simplify the user interface"

### Navigation map

- "A complete content model really consists of two parts: the content model itself, and a navigation map that shows how all the different interaction contexts are interconnected so that the user can navigate among them. In practice, we develop these two views of the interface contents in tandem"
- "The navigation map complements the content model showing the possible paths or transitions interconnecting all the views (interaction contexts) in the user interface"
- The FAQ calls it the "context navigation map showing how users move from one context to another in the course of enacting use cases"; the book's section is "The Context Navigation Map"
- How the contexts are connected is the architecture: "How these are interconnected is an important part of the overall organization--the architecture--of the user interface"
- The notation of 1998 has symbols for five kinds of context and three kinds of transition
  - Contexts: "any interaction context", "screen or display", "window", "dialogue or message", and "panel or page within tabbed or other compound dialogue"
  - Transitions: "context transition triggered by 'action'", with the action written on the arrow; "context transition with implied return"; and "context transition in either direction"
- The map is derived from the task model: "The partitioning of the total user interface into subparts, as represented by the navigation map, is determined based on the interrelationships among task cases"
- It is checked by walking the task cases through it: "Inefficiencies arising from navigation among interaction contexts or the absence of certain optional tools or materials are readily discovered at this stage"
- Examples in the sources
  - A small tool for recording usability defects: a partial map in which one context is called "Main", with transitions labeled by actions such as "[Load]" and "[Print]"
  - A web application for classroom teachers: 14 user roles and 142 task cases led to "a draft navigation map with just over 40 interaction contexts"
- A navigation pattern can be written with canonical components. "Detail View Navigation" puts controls for the prior and next item on each detail view, so the user does not return to the list to open the next item

### Navigation architecture and the visual and interaction scheme

Two artefacts frame all the contexts, and the 2002 paper keeps both apart from the navigation map:

- "Navigation architecture specifies how the overall user interface is organized into interaction contexts, collections, and groups, how these are presented to users, and how users navigate among these. At a minimum, the navigation architecture identifies all the interaction contexts and how these are interconnected, but it is advantageous to have more"
  - Its example: "tabbed notebooks accessed through a set of command buttons on a central dispatch dialog, with sections within notebook pages reached through shortcuts arrayed in a menu-like bar across the top of each notebook page"
- "the visual and interaction scheme, a sort of abstract style guide. It briefly describes the basic recurrent visual elements that will be used throughout the design as well as the common layouts, visual arrangements, or templates that apply to various interaction contexts"
  - Its examples: "a basic layout grid with a modified tree-view in the left-most column for primary navigation and a set of view controls across the top for secondary navigation", and "a distinct color should identify all editable fields"
- Both "must be based on a complete task model that includes all identified tasks, not just those to be tackled on the first or early iterations"
- The reason is that the architecture of a user interface cannot be refactored later like code: "redesigning user interface architecture is unavoidably disruptive" for users who have learned it
- The minimal up-front design is three things
  1. "an overall organization for all the parts of the user interface that fits with the structure of user tasks"
  2. "a versatile common scheme for navigation among all the parts"
  3. "a visual and interaction scheme that provides a consistent look-and-feel to support user tasks"
- The sources read define no main window, frame, or shell as a model element. "Main" appears only as the name of a context in one example. What frames the contexts is the navigation architecture and the visual and interaction scheme, as in the classroom application, with "a three-level visible hierarchy" of "thumb tabs, hanging folders, and file folders", whose top-level panel "contracts to provide more working space once a starting point is selected"

## Content model and abstract prototypes

What each interaction context contains.

### Content model and abstract prototype

- "A content model represents the contents of a user interface--what it contains--without regard for the details of what the user interface looks like or how it behaves" -- 1998
- "Content models represent the contents of user interfaces and their various constituent sections or parts independent of details of appearance and behavior. [...] they are sometimes referred to as abstract prototypes" -- 2003
- "Content models help clarify and define what a user interface must contain and how its contents are partitioned before its design is worked out in detail"
- The authors call it "a high-fidelity abstract model", not a low-fidelity prototype
- The papers nest the two terms differently
  - 1998: the complete content model is the content model itself plus the navigation map
  - 2000 and 2001: "an abstract prototype consists of a content model and a navigation map"; the glossary of 2000 calls a content model "an abstract prototype representing only the abstract tools and materials in a view independent of their appearance, behavior, or layout"
  - 2003: "The interface content model consists of a set of abstract prototypes representing the contents of the various parts of the user interface and a navigation map representing the interconnections among all these parts"
  - The structure is the same in all of them: one description of the contents of each interaction context, and one map of how the contexts connect

### Tools and materials

- "Materials are simply the stuff that users are interested in seeing or manipulating, tools are what enables users to do things with materials"
- "Abstract tools represent commands, operations, operators, or other active components that cause an action of some sort. Abstract materials consist of the data, information, containers or objects that are operated upon or affected by tools"
- "In software or Web-based applications, materials are the containers, content, information, data, or other user interface objects operated upon or manipulated in the course of task performance. [...] Tools are the actions, operators, mechanisms, or controls that can be used to create, manipulate, transform, or operate upon materials"
- Many features are both: "hybrids that are simultaneously containers and active controls", such as a text entry box
- The idea comes from work design: "The effective support of work of any kind requires the assembling and organizing of collections of tools and materials needed for the performance of particular tasks or closely related sets of tasks"
- Materials come first: "we get better results by figuring out first how to meet the information needs of users. Once the data and information requirements are met, the tools and functions needed to manipulate or transform these materials are easily identified"
- On paper, a context is a sheet, and tools and materials are sticky notes: "hot colors for tools and cool ones for materials"
- Components can be grouped and nested, and an operation can be placed on the material it operates on

### Canonical abstract components

- They came out of a workshop of practitioners in 2000, against the problems of free-form components: names hard to find, tools hard to tell from materials, and models cut off from the domain and from the final design
- A canonical component is "one of a standard set of abstract tools and materials". "Each canonical abstract component has a specific interactive function represented by a symbolic graphical identifier and a descriptive name"
- It is defined by its function for the user, not by a kind of widget: this distinguishes it from the Abstract Interaction Objects of other authors, each of which abstracts a specific kind of control, such as a drop-down list
- The notation starts from two symbols, a square for a container and an arrow for a tool. Combined, they make a hybrid, or active material
- The set of 2003, with one example each from the source
  - Tools: action/operation (generic, "Print symbol table"), start/go/to ("Confirm purchase"), stop/end/complete ("Interrupt test"), select ("Object selector"), create ("New customer"), delete/erase ("Clear form"), modify ("Edit client details"), move ("Move up/down"), duplicate ("Copy address"), perform and return ("Set print layout"), toggle ("Bold on/off"), and view ("Switch to summary")
  - Materials: container (generic, "Configuration holder"), element ("Customer ID"), collection ("Personal addresses"), and notification ("Email delivery failure")
  - Hybrids: active material (generic, "Resizable chart"), input/accepter ("Accept search terms"), editable element ("Next appointment date"), editable collection ("Text object properties"), selectable collection ("Font selection"), selectable action set ("Zoom scale selection"), and selectable view set ("Set display mode")
- The paper counts "a stable collection of 21 components: 3 generic components, 11 specialized abstract tools, 3 specialized abstract containers, and 7 abstract hybrids"; its tables list 12 tools, 4 materials, and 7 hybrids, the generic ones included
- The notation adds "annotation (curly brackets), conceptual grouping (dashed outlines), and repetition of interface elements (triple chevron)"
- Naming, from 2000: a material is named by its contents, "the object, class, data element, or the like being represented"; a tool is named by its action, and an operation names its material where needed; a notification is named by its message or condition
- A **canonical abstract prototype** "is an abstract prototype constructed from a standardized set of abstract components. Canonical abstract components model function, size, and position within interaction contexts, but not appearance or detailed behavior"

### Forms of abstract prototype

- From the most abstract to the most realistic
  - Content inventory: "simple lists inventorying the information and controls to be collected within a given interaction context, such as, a window, dialog box, page, or screen"
  - Visual content inventory: sticky notes on a sheet, where position also counts
  - Wire-frame schematic: the areas the contents occupy
  - Canonical abstract prototype: an abstract layout of canonical components, with relative size and position
  - Low-fidelity and high-fidelity paper prototypes, mockups, and working simulations
- "The more abstract models facilitate solving problems in user interface organization, navigation, or overall architecture, leaving aside the details, while realistic prototypes help resolve detail design decisions"
- A text-only form "merely lists the views and their contents", for web projects or very large problems. The example of 2000, with its nesting:

```text
Context: Film Viewing and Editing
    Accept: Film Clip Identifier and Name
        Do: Find
    Collection: Film Clip List
        Modify: Name
        Duplicate
        Delete
        Select
    Element: Film Clip View
        Element: Frame Image
        Element: Frame
        Element: Time
        Duplicate
        Delete
    Do: Back 1 Frame
    Do: Up 1 Frame
    Do: Play
    Do: Stop
```

### From task cases to contents

- "the interface content model is derived from essential use cases"
- The steps, from 2003: "For each cluster of closely related task cases, an interaction context is provisionally defined. For each task case in a cluster, the defining dialog or narrative is examined. For each step in the narrative, the interface contents necessary for performance of the step are identified and appropriate abstract tools and materials are added to the contents of the interaction context"
- Then the layout: "Area is allocated based on such things as importance, complexity, and user focus", and components are placed by workflow and by their semantic relationships
- "There is usually a relatively simple, if not perfectly one-to-one, mapping from steps to abstract tools and materials"
- The result "is a complete but abstract provisional design for the entire user interface", validated "by walking through task cases or scenarios"

The example of 2000 puts a task case beside the content model of its context:

```text
Task case
  User intentions:          pick test {[modify] [set printing]}; confirm & start
  System responsibilities:  show standard test list; show test configuration; run test & report
  Extensions:               {reset; stop test}; {error}

Interaction context "Standard test running"
  test list, configuration display, status display,
  test changer, print option setter, test starter, test stopper
```

### From abstract prototype to design

- The translation has two parts. "Visual design involves (a) the selection or design of visual components to realize each canonical component combined with (b) the layout of these visual components within a view or context in the interface. Interaction design involves (a) the selection or devising of interaction idioms, (b) describing the required behavior of the interface and underlying system, and (c) organizing the workflow or sequence of interaction within and between views or contexts"
- A canonical component narrows the choice: it "has only a certain number of plausible realizations within any given implementation environment and visual vocabulary. Thus, for example, an abstract Toggle could be realized in HTML using a checkbox, a pair of radio buttons, or a two-item selection list"
- "For any particular implementation environment, the various available realizations can be cataloged in advance for each different canonical component"
- The first translation is "one abstract component implemented as a single standard GUI widget". Better designs combine components, such as one combo box for a name and a selector
- "the need for or advantages of custom, original user interface components with novel appearance and/or behavior becomes apparent from the abstract prototype, which can then serve as a guide for designing the new components"
- The authors reject generating the interface from the models: "systematization is not equivalent to mechanization"
- Canonical abstract prototypes are for design decisions, not for deploying one interface to many environments; the paper sets them against Abstract User Interfaces, which aim at that "plasticity"

## Links between the models

How the design traces back to the tasks and to the domain.

### Interaction contexts and task cases

- "Conceptually, a straightforward and direct derivation links the final design back to task cases supporting user roles. Each page, form, or other interaction context corresponds to an abstract prototype supporting a cluster of interrelated task cases. The actual buttons, links, tables, displays, and other features are derived directly from abstract components which realize specific steps within supported task cases"
- "Abstract components are incorporated into abstract prototypes based on the particular tools and materials needed to realize each step in those task cases to be supported together within a given part of the user interface"
- The links a tool should keep, from 2003
  - A tool "would enable the designer to move between interaction contexts and the task cases they support or between steps in a narrative and the abstract components supporting the steps"
  - "the linkage must be more than a connection from an abstract interaction context to a screen design; features as drawn in the 'paper prototype' need to be linked with particular abstract components in the abstract prototype"
  - Designers and engineers should "trace forward from task cases to abstract contents to actual code and from GUI features as designed and programmed back to steps in a task narrative"
- "any given feature of the user interface design can be simply traced to some part of the abstract prototype that derived directly from some element of the task cases that, in turn, support some one or more user roles"
- After design, "each interaction context within it and its associated task cases become grist for the programming mill"
- "use cases, as task cases or system use cases, form the common thread that interconnects the various models and activities in the process"

### Contents and the domain

- "The domain model, which captures the core concepts of the application, is developed and refined concurrently and collaboratively throughout the process and serves to link the various design models. For example, object classes referred to in the narrative body of task cases correspond to those in the contents of abstract prototypes on which the realized presentation and interaction design are based. The domain model in turn maps to the internal object design"
- Names of components must use "the vocabulary of the domain and of the users, just as with all other models in usage-centered design"
- The failure that led to this rule: when domain terms "are abandoned in the content model in the interest of abstraction, the model [...] can become disconnected from the other design models". On one project, "the design team frequently had to go back and rediscover what domain objects were involved within each view before devising a visual prototype"
- So a material is named after the domain object it holds, and a canonical prototype is "described in terms of the vocabulary of users and of the application domain"

### Business rules

- Rules "can apply to or be associated with any part of a use case, a use case as a whole, or the relationships among use cases", and are referred to "by name and/or identifier"
- A rule reaches the interface through the use cases: "A rule requiring regular update of passwords, for instance, mandates a means to inform the user when an update is needed and a means for changing the password accessible from within the log-in context"
- "Strictly speaking, a use case model is incomplete as a specification unless the associated business rules are included or connected in some manner"

## What was checked

- Read in full: the first seven papers listed above, the FAQ, and the Wikipedia article
- Read in part, for the passages on roles, activities, and interaction contexts: Users, Roles, and Personas; Activity Modeling; and the case study by Karner and Droschl
- The book was not read, only its table of contents at the publisher. Its own definitions, its glossary (appendix C), and its chapter 6 on interface contents and the context navigation map were not seen. What this note says of the book is what the later papers say of its models
- The versions read are the authors' preprint and draft, not the published versions in LNCS 2844 (2003) and IEEE Software 19 (2) (2002)
- Not read: "Essential Modeling: Use Cases for User Interfaces" (1995), and the pattern paper on Detail View Navigation, known only from its summary in the paper of 2003
- The terms vary between papers: working space, workplace, view, and interaction context; essential use case and task case; use case map and task case map; content model within the abstract prototype, or the reverse. This note uses interaction context, task case, task case map, content model, and navigation map, as the papers after 2001 mostly do
