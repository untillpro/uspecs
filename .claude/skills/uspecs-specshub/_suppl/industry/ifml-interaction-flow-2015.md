# IFML, the Interaction Flow Modeling Language

IFML is the OMG's modeling language for the front end of an application: what the user sees, the events that the user and the system can raise, and what each event does to the interface and to the business logic. Version 1.0 is dated February 2015 (formal/2015-02-05). OMG adopted IFML in March 2013, its Architecture Board approved version 1.0 in March 2014, and it was published in March 2015. Marco Brambilla and Piero Fraternali, of WebRatio and Politecnico di Milano, wrote it, drawing on ten years of WebML and WebRatio. Its main idea is one platform-independent model (PIM) of the front end, drawn in one kind of diagram: view containers nested in each other, view components inside them that are bound to a UML domain model, and events whose flows lead to other view elements or to actions. Transformations map the model to web, desktop, or mobile platforms. The widgets that raise events, the layout, and the style are left to the platform and to other models.

Refs:

- [IFML 1.0, OMG formal/2015-02-05, the specification as PDF](https://www.omg.org/spec/IFML/1.0/PDF) -- clauses 1 to 11 and the informative Annexes A to E, read as text extracted from the PDF
- [ifml.org, home](https://www.ifml.org/)
- [ifml.org, Scope](https://www.ifml.org/scope/)
- [ifml.org, IFML primer](https://www.ifml.org/ifml-primer/)
- [ifml.org, Book](https://www.ifml.org/ifml-book/)
- [ifml.org, Webinars on IFML and integration with UML/BPMN](https://www.ifml.org/webinars-on-ifml-and-integration-with-umlbpmn/), 2013
- [Brambilla and Fraternali, Interaction Flow Modeling Language, Morgan Kaufmann, 2014, the publisher's page](https://shop.elsevier.com/books/interaction-flow-modeling-language/brambilla/978-0-12-800108-0) -- the description and the table of contents only; the text of the book is not freely readable, and O'Reilly, ScienceDirect, and Scribd refused access
- [Brambilla, Interaction Flow Modeling Language: Model-Driven Development of Software Front Ends, slides, December 2013](https://sepl.dibris.unige.it/documents/2013-12-02_IFML-Genova-Nov-2013.pdf) -- a talk by the main author, given before version 1.0
- [Interaction Flow Modeling Language, Wikipedia](https://en.wikipedia.org/wiki/Interaction_Flow_Modeling_Language)

## Scope

What IFML describes, and what it leaves to other models.

- IFML describes "the principal dimensions of an application front-end: the view part of the application, made of view containers and view components; the objects that embody the state of the application, and the references to business logic actions that can be executed; the binding of view components to data objects and events; the control logic that determines the actions to be executed after an event occurrence; and the distribution of control, data, and business logic at the different tiers of the architecture"
- "The focus of the description is on the structure and behavior of the application as perceived by the end user." Business and data components are described only in "those aspects that have a direct influence on the user's experience"
- In terms of Model-View-Controller, "the focus of IFML is on the view part", and IFML also records how the view depends on the other two parts
  - View: "the view composition and the description of the elements that it exposes to the user for interaction"
  - Controller: "the relevant events that the controller must take care of"
  - Model: "the references to the data objects that embody the state of the application and are published in the user interface, as well as of the reference to the actions that are triggered by the interaction of the user"
- An IFML model has five design perspectives
  - View structure: "the definition of view containers, their nesting relationships, their visibility, and their reachability"
  - View content: "the definition of view components, i.e., content and data entry elements contained within view containers"
  - Events: "the definition of events that may affect the state of the user interface. Events can be produced by the user's interaction, by the application, or by an external system."
  - Event transition: "the definition of the effect of an event on the user interface. The effect can be the change of the view container or of the content displayed, the triggering of an action, or both."
  - Parameter binding: "the definition of the input-output dependencies between view components and between view components and actions"
- Left to other models
  - The inside of an action "can be described using any action model", such as UML class and collaboration diagrams for a method, or SoaML for a web service
  - The objects: "The object model underlying the application can be described with any structural diagram, for example with a UML class diagram or a Common Warehouse Metamodel (CWM) diagram"
  - The presentation, by the Scope page of ifml.org: "IFML does not cover the modeling of the presentation issues", that is layout, style, and look and feel, nor 2D and 3D graphics, video games, and "other highly interactive applications". Brambilla's slides say "No definition of graphics and styles" and "Components independent of concrete widgets and presentation"
  - The specification has no such sentence. It lists "connection with the business logic and the presentation" among the perspectives of the front end, and its only style, IFMLStyle in clause 10, is the style of the diagram, not of the application: "An IFMLStyle represents appearance options for IFMLDiagramElements." Its attributes are a fill color, a font name, and a font size
- The specification has four artifacts: the metamodel in MOF, a UML profile, a visual syntax, and XMI for interchange. The visual syntax is "a unique diagram capable of compacting the aspects of the user interface that are otherwise expressed separately with UML class diagrams, state machine, and composite structure diagrams"
  - Its shapes, as clause 10 names them: "the ViewContainer box, ViewComponentPart box, Form ViewComponent rounded box", "the Event ball or Action hexagon notation", and "An edge that may be dashed or solid (e.g., NavigationFlows and DataFlows)"
- Its design principles: be concise, be extensible, be implementable by code generators, allow model-level reuse of "reusable design patterns", and infer defaults, "e.g., automatic inference of the parameters that need to be passed from a component to another at the modeling level"
- The specification has no glossary: "There are no formal definitions of terms in this specification."

## The model

How an IFML model is organized.

- **IFMLModel**: "the top-level container of all other elements in an IFML model. All model elements are grouped into two submodels, the InteractionFlowModel and the DomainModel." It may also hold Viewpoints
- **InteractionFlowModel**: "the user view of the whole application". Its elements have seven direct subtypes: InteractionFlowElement, InteractionFlow, ParameterBindingGroup, ParameterBinding, Parameter, Expression, and Module
- **InteractionFlowElement**: the nodes of the flows. InteractionFlowElements "represent pieces of the system such as Actions, Events, ViewElements, and ViewComponentParts, which participate in user interaction flows through InteractionFlow connections". Each holds Parameters, and may have incoming and outgoing flows
- **DomainModel**: "the business domain view of the application"; see Content binding and the domain model below
- **Viewpoint**: "a reference to an interrelated set of InteractionFlowModelElements, which as a whole define a functional portion of the system. The purpose of a Viewpoint is to facilitate the comprehension of a complex system, to allow or disallow access to the system by a specific UserRole, or to adapt the system to a specific context change." Each Viewpoint has one Context
- **Element**: every element has an `id`, and a NamedElement has a `name`. Any element can carry Constraints and Annotations
- Three packages: Core, Extensions, and DataTypes
  - The Extensions package is "provided as an example for the IFML extension mechanism". Extensions "must therefore refine the semantics of the IFML concepts, and not modify it"
  - Only these can be extended: ViewContainer, ViewComponent, ViewComponentPart, Event, DomainConcept and FeatureConcept, BehaviorConcept and BehavioralFeatureConcept. "Extensions of other elements are not allowed."

## View elements

What the user sees. "The elements of an IFML model that are visible at the user interface level are called ViewElements, which are specialized in ViewContainers and ViewComponents."

### ViewContainer

- Definition: "A ViewContainer is an element of the interface that aggregates other ViewContainers and/or ViewElements displaying content."
- In the concept list: "An element of the interface that comprises elements displaying content and supporting interaction and/or other ViewContainers." Its examples at the implementation level are a web page, a window, and a pane
- "ViewContainers can contain ViewElements (namely other ViewContainers or ViewComponents) or Actions."
- The top level: a desktop or rich internet application "can be modeled as having one top-level container, the main window; instead, a Web application can be modeled as having multiple top-containers, one for every dynamic page template"
- Nesting: "The child view containers nested within a parent view container can be displayed simultaneously (e.g., an object pane and a property pane) or in mutual exclusion (e.g., two alternative tabs)."
- The kinds are three flags on one class, not subclasses: "A ViewContainer may be landmark, XOR, and/or default."
  - **XOR**: "A ViewContainer comprising child ViewContainers that are displayed alternatively." Its examples are tabbed panes in Java and frames in HTML. With `isXOR`, the contained elements "will be presented to the user only one at a time, as the user interacts with the system. One of the contained ViewContainers must have attribute isDefault = true."
  - **Default**: "A ViewContainer that will be presented by default to the user, when its enclosing container is accessed." The constraint `defaultMustHaveXorParent` allows it only inside an XOR parent
  - **Landmark**: "A ViewContainer that is reachable from any other element of the user interface without having explicit incoming InteractionFlows." Example: "A logout link in HTML sites that is visible in every page." The flag "represents an implicit link between all the other ViewElements and the ViewContainer". "ViewContainers that are not landmark may be reached only with an InteractionFlow."
  - The notation marks them [XOR], [D], and [L]. A landmark "reduces the number of navigation events that need to be explicitly represented"
  - The source disagrees with itself here: the constraint `xorMustHaveADefaultParent` demands one default child, but in the e-mail example of Annex A, "None of these alternate view containers is the default one, because they are all accessed as a consequence of an explicit user's choice."
- Extensions of ViewContainer
  - **Window**: "A ViewContainer rendered as a window", such as "An HTML page or a desktop window". Its attributes are `isNewWindow` and `isModal`
  - A modal window "blocks interaction in all other previously active containers"; a modeless one "is superimposed over all other previously active containers, which remain active"
  - **Menu**: "Menus represent sets of interactive buttons or links that lead to some target container. Menus cannot contain subcontainers or ViewComponents."
- Where the application starts: the metamodel has no attribute for it
  - The e-mail example of Annex A starts in the default child of an XOR top container: "By default, when the application is accessed, the container for managing MailMessages is presented."
  - The HTML mapping of Annex E names `index` the page of the first-level container marked as home, a mark that the metamodel does not define. The WPF mapping of Annex C opens "one window (the startup one)"

### ViewComponent

- Definition: "A ViewComponent is an element of the user interface that displays content or accepts input. A ViewComponent may be bound to a ContentBinding through its association with ViewComponentPart."
- "ViewComponents exist only inside ViewContainers." A ViewComponent "may correspond e.g., to a form, a data grid, or an image gallery". The examples at the implementation level: "An HTML list. A JavaScript image gallery. An input form."
- It has input and output parameters: "a view component for showing the properties of an object can have as an input parameter the identifier of the object to display; a data entry form or a list of items can have as output parameters the values input or the item selected by the user"
- Extensions, given as examples
  - **List**: "used to display a list of DataBinding instances. When the List ViewComponent is associated with an Event, it means that each DataBinding instance displayed by the component may trigger the Event." It has exactly one DataBinding
  - **Details**: "used to display the details of a DataBinding instance". It has exactly one DataBinding
  - **Form**: "represents input forms where user can submit information through Fields (SimpleFields or SelectionFields). It comprises at least one Field and typically at least one OnSubmitEvent."
  - **Field**: "a value-type pair whose value may be displayed to the user or serves as a means for capturing input from the user. Fields also behave as Parameters". It is a SimpleField or a SelectionField, and a SelectionField has `isMultiSelection`
  - **Slot**: "a value placeholder for a Field"
  - **ValidationRule**: "a Constraint, which, when evaluated, determines if the content of a Field or group of Fields is valid or not"
- Annex A shows how to add a component of one's own: a MultiChoiceList extends List with events for selecting several items and for acting on the whole set

### ViewComponentPart

- Definition: "A ViewComponentPart is an InteractionFlowElement that may not live outside the context of a ViewComponent. A ViewComponentPart may trigger Events and have incoming and outgoing InteractionFlows."
- In the concept list: "A part of a ViewComponent that may not live by its own. It can trigger Events and have outgoing and incoming InteractionFlows. A ViewComponentPart may contain other ViewComponentParts." Example: "Fields in a form"
- Some parts are visible, some are not: "a RichTextField is a ViewComponentPart that is visible to the user, may trigger events, and may receive values through parameter passing, while a Slot is a value placeholder that is not visible to the user"
- The binding to data is itself a part: ContentBinding, with DataBinding and DynamicBehavior under it, ConditionalExpression, and VisualizationAttribute are ViewComponentParts, as are Field and Slot. The data source of a component, its query, and the attributes it shows all sit inside the component
- ViewElements, ViewComponentParts, and Events can have an ActivationExpression: "if it evaluates to true, the element is active, otherwise the element is inactive"

## Events, actions, and flows

What happens when the user or the system does something.

### Event

- Definition: "An Event is an occurrence that can affect the state of the application." In the concept list: "An occurrence that affects the state of the application."
- Two kinds
  - **CatchingEvent**: "events that are captured in the UI and that trigger a subsequent interface change"
    - **ViewElementEvent**: a user interaction, owned by a ViewElement or a ViewComponentPart, "e.g., with the click on a hyperlink or on a button". Its extensions are OnSelectEvent and OnSubmitEvent
    - **ActionEvent**: owned by an Action, raised "during its execution or when it terminates, normally or with an exception"
    - **SystemEvent**: stand-alone, of the type `actionCompletion`, `specialCondition` ("such as data base connection loss, network loss"), or `time`. Its extension OnLoadEvent is "triggered by the system when a ViewElement is completely computed and rendered"
    - **LandingEvent**: the destination of a JumpEvent
  - **ThrowingEvent**: "events that are generated by the UI". Its extensions are JumpEvent, which redirects a flow to a LandingEvent, and SetContextEvent, "launched every time a ContextVariable is set or assigned a new value"
- The widget is not modeled: "Events in concrete are rendered as interactors, which depend on the specific platform and therefore are not modeled in IFML but produced by the PIM to Platform-Specific Model (PSM) transformation rules. For example, the scrolling of an image gallery may be implemented as a link in an HTML application and as a flip gesture in a mobile phone application."
- An event with several outgoing flows may have an InteractionFlowExpression, which chooses the flows to follow. "When an Event occurs and it has no InteractionFlowExpression, all the InteractionFlows associated with the event are followed."
- An ActivationExpression enables or disables an event: "disabling a ViewElementEvent means, for example, that the UI element (e.g., a button) that triggers an InteractionFlow is disabled"
- The name of an event can drive the implementation: it "can be used to generate the labels of buttons and links, the tool tips of commands, and other similar usability aids" (Annex A)

### Action

- Definition: "An Action is an InteractionFlowElement that represents a piece of business logic triggered by an Event." In the concept list, "it can be server side (the default) or client-side, denoted as [Client]", with the examples "A database update. The sending of an email. The spell checking of a text."
- It reaches the business logic through exactly one DynamicBehavior, and "may reference behavior models describing the actual business logic to be performed"
- It runs before the interface changes: "An event can also cause the triggering of an action, which is executed prior to updating the state of the user interface"
- The default outcome: "If no ActionEvent (and corresponding outgoing flow) is specified, IFML assumes as default an ActionEvent and NavigationFlow that lead back to the ViewComponent or ViewContainer from which the navigation to the Action was launched."
- Actions do not chain: the constraint `actionsCannotCallActions` forbids a flow from the event of an action to another action. "The specification of composite action flows is not allowed but the internal functioning of an action could be specified with an orchestration model (e.g., a UML activity diagram, a SOAML specification, etc.)."

### NavigationFlow and DataFlow

- **InteractionFlow**: "a directed connection between ViewElements or ViewElements and Actions, which enables communication between them by means of Parameter passing". "The interaction flow expresses a change of state of the user interface: the occurrence of the event causes a transition of state that produces a change in the user interface."
- **NavigationFlow**: "A NavigationFlow represents navigation or change of ViewElement focus, the triggering of Action processing, or a SystemEvent. NavigationFlows are followed when Events are triggered. NavigationFlows connect Events of ViewContainers, ViewComponents, ViewComponentParts, or Actions with other InteractionFlowElements."
  - In the concept list: "Update of the interface elements in view or triggering of an action caused by the occurrence of an event. Data may be associated with the flow through parameter bindings."
  - "When a NavigationFlow is triggered, a corresponding set of DataFlows may be triggered, at the purpose of carrying further parameters to the target InteractionFlowElement."
- **DataFlow**: "A DataFlow is a kind of InteractionFlow used for passing context information between InteractionFlowElements. DataFlows are triggered by NavigationFlows causing Parameter passing but no navigation." "The target of a DataFlow cannot be an Event."
  - In the concept list: "Data passing between ViewComponents or Action as consequence of a previous user interaction."
  - A NavigationFlow leaves an Event; a DataFlow leaves the element that holds the parameter. In Annex A an action receives the selected messages "through a DataFlow (dashed arrow) coming from the MessageToolbar ViewContainer"

### Parameters and parameter binding

- **Parameter**: "A Parameter is a typed name, whose instances hold values. Parameters are held by InteractionFlowElements, i.e., ViewElements, ViewComponentParts, Ports, and Actions. Parameters flow between InteractionFlowElements when Events are triggered."
  - Its direction is in, out, or inout. "Default direction is input"
  - It "may be of a primitive type or a complex type such as object or collection of objects", and it can have a default value
  - "Parameters may correspond to elements of the user interface (for instance, fields in a form), determining whether the element of the user interface is read-only or modifiable."
  - Its scope is the element that holds it, plus the flows in and out. A parameter of a ViewContainer can be used by everything that the container contains
- **ParameterBinding**: "A ParameterBinding connects an output Parameter of a source InteractionFlowElement with an input Parameter of a target InteractionFlowElement." A **ParameterBindingGroup** "aggregates all the ParameterBindings of an InteractionFlow"
  - The concept list words it the other way round: "Specification that an input parameter of a source is associated with an output parameter of a target." The texts of 7.2 and 8.1.5 agree with the class definition
  - A binding need not be drawn when it can be inferred: a component "may specify default input and output parameters, so that the parameter binding can be inferred and need not be explicitly represented" (Annex A)
- **Expression**: it has a `body` and a `language`, "e.g., OCL, Java, etc.", and it "must be side effect free"

### Execution

- The content of a ViewContainer is computed when a flow enters it from another container, or when an event inside it navigates to an element in the same top-level container
- When several flows bring a value for the same parameter, a tool picks one: non-deterministically, by priorities set at design time, or by a mix of both
- Without history, the components are computed "as if the ViewContainer was accessed for the first time". With history, they use the input values they had before the last navigation
- A ViewComponent is computable when it has no incoming flows, or when the components it depends on are computed and all its input parameters have values

## Content binding and the domain model

How view components reach data and logic.

- **DomainModel**: "The DomainModel is a model that contains content elements that ViewComponents may access to retrieve information, process it, and show it to the user. The DomainModel also stores information captured from the user. The DomainModel is presumed to be represented in UML and therefore consists of a set of UML model elements."
  - It holds four kinds of DomainElement: DomainConcept (a concept, class, or entity), FeatureConcept (an attribute or property), BehaviorConcept (a behavior, such as a UML dynamic diagram), and BehavioralFeatureConcept (an operation, such as a class method)
  - Each has a UML subclass: UMLDomainConcept refers to a UML Classifier, UMLStructuralFeature to a StructuralFeature, UMLBehavior to a Behavior, and UMLBehavioralFeature to a BehavioralFeature
  - DomainConcept exists "to allow extensibility in terms of concepts from different modeling languages representing the DomainModel"
- **ContentBinding**: "ViewComponents may retrieve content by means of the ContentBinding. ContentBinding represents any source of content." It has an optional URI of the resource, and it cannot raise user events
  - **DataBinding**: "DataBinding represents the binding of the system with an instance of an element of the DomainModel such as a table, an object, an XML file, etc." It refers to exactly one DomainConcept: "A concept specifying the data structure to which the ViewComponent is bound, such as a UML class, a table in a relational data base, or an XML file."
  - **ConditionalExpression**: "a predefined query expression associated with a DataBinding. When a ConditionalExpression is present, the DataBinding is queried by applying the query in the ConditionalExpression for retrieving content."
  - **VisualizationAttribute**: it determines "the features obtained from a DataBinding that may be shown to the user, such as a data base column or an XML element or attribute". Each refers to one FeatureConcept
  - **DynamicBehavior**: "the binding of the system with a service or operation, which may be invoked in order to carry out business logic or return content". It refers to a BehavioralFeatureConcept or to a BehaviorConcept, never both
- Taken together: a List or a Details holds exactly one DataBinding, which names one DomainConcept, narrows it with ConditionalExpressions, and shows the FeatureConcepts that its VisualizationAttributes name. An Action reaches logic through a DynamicBehavior
- The examples start from the domain model: Annex A opens with "The Domain Model" of an e-mail application, and Annex B gives a domain model and a process model before the interaction flow
- In the book, chapter 3, "Domain modeling", comes before the chapters on the interface
- Brambilla's slides: "DataBinding to classes and attributes of UML Class Diagrams", and actions connected to "UML methods of classes" or to "whole UML dynamic diagrams"

## Context and viewpoints

The word "Context" is IFML's own. It names a runtime notion: who uses the application, on which device, and where. It selects a Viewpoint, a part of the model; it is not a section of a model or of a document.

- **Context**: "The Context is a runtime aspect of the system that determines how the user interface should be configured. A Context has several dimensions that represent not only the user's identity and preferences, but also the interaction environment of the system. Context is composed of one or more ContextDimensions and may comprise ContextVariables."
  - The overview adds "the content that it may display", and "The configuration and content of the user interface is determined by the ViewPoint, and thus Context is related to ViewPoint."
- **ContextDimension**: "ContextDimensions are dimensions of the Context that represent not only the user's identity and preferences, but also the interaction environment of the system. ContextDimension has the specializations UserRole, Device, and Position. When the user context satisfies all required ContextDimensions, access is granted to the ViewElements of the Viewpoint and to the Events that may be triggered on them."
  - **UserRole**: "a role played by a human user or external system that accesses the application through its user interface"
  - **Device**: "any device such as desktop, laptop, smart phone, tablet, or any other device from which the application may be accessed"
  - **Position**: "the location and orientation of a device from which the application is accessed"
  - "ContextDimension may be specialized to represent other dimensions, such as user preferences, etc."
- **ContextVariable**: "a name-value pair that allows to store information associated to the current Context". A SimpleContextVariable holds a primitive value, and a DataContextVariable refers to a DataBinding. Its scope is the application, the user session, or one ViewContainer
- In the UML profile, the stereotypes «ContextDimension», «UserRole», «Device», and «Position» extend `UML::UseCases::Actor`
- Brambilla's slides: "User context: the user status in the current instant of the interaction (position, history, machine, platform,…)"
- The book has a section 4.6, "Context and Viewpoint"

## Modules

Reuse of a part of a model.

- **ModuleDefinition**: "A ModuleDefinition is a fully functional collection of user InteractionFlowModelElements and their corresponding Actions, which may be reused for improving IFML model maintainability." It exchanges parameters with the outside through input and output PortDefinitions. ModulePackages group ModuleDefinitions in a hierarchy
- **Module**: "A Module is a named reference to a ModuleDefinition, which allows reuse of the model part specified in the ModuleDefinition." Each of its Ports refers to a PortDefinition: "An input Port (i.e., a Port referencing an input PortDefinition) has incoming InteractionFlows from the outside of the Module, for receiving input Parameters. An output Port has outgoing InteractionFlows to the outside of the Module, for shipping output Parameters."
- In the concept list: "Piece of user interface and its corresponding actions, which may be reused for improving IFML models maintainability."
- A module is closed: "InteractionFlowModelElements contained in a Module may not be shared or referenced by other Modules or by the main InteractionFlowModel." It can be swapped: "Modules may be replaced by other Modules or InteractionFlowElements with the same input and output parameters."
- A module can implement a step of a process: a ModuleDefinition "may comprise a reference to a BPMN Activity (meaning that the Module implements that Activity)". The ActivityConcept it refers to can also be one of the "Activities in UML Activity Diagrams"
- Annex B packages the payment of an online bookstore as a module: "the part of the model that deals with the payment management can be packaged into a specific module"

## Use cases, processes, and requirements

- The specification does not relate IFML to use cases in its text. Use cases appear only in the UML profile, where the stereotypes of the context dimensions extend `UML::UseCases::Actor`
- Requirements appear once, as a benefit: IFML "enables the communication of interface and interaction design to non-technical stakeholders, permitting validation of requirements from subject matter experts (SMEs) and clients sooner in the development process"
- The link that the metamodel does have is to processes: a ModuleDefinition can implement a BPMN Activity, or an activity of a UML activity diagram
- Annex B builds its example in this order: domain model, process model, "Model of the User Interaction Flow", then system modeling. "IFML can be suitably used together with UML models and other OMG standards (e.g., BPM models)", and "UML sequence diagrams complement IFML models at the purpose of highlighting sequences of activation of client- and server-side components depending on user interaction events"
- Brambilla's slides of 2013 give the method that the specification leaves out
  - "Each use case can be described by" "A business process", "A plain UI description in IFML", and "Some UML dynamic diagrams (e.g., activity, sequence, …)"
  - For BPMN: "The UI of each activity can be described by" "An IFML module"
  - A slide titled "Example of UML - IFML mapping" sets a use case diagram and sequence diagrams beside an IFML model, with the note "IFML models can be reworked or refined after being generated"
  - The process of WebRatio: a BPMN model written by hand, an "Automatic transformation of BPMN to IFML", then "Possible manual refinement of IFML models"
- ifml.org announced a webinar on "using it together with BPMN diagrams, UML use case, activity diagrams, sequence diagrams, and class diagrams": "IFML is the missing piece for modeling the front end of software applications and perfectly complements other modeling dimensions in broad system modeling projects."
- The book, by its description, goes "from visual specifications of requirements to design and code production", and "Shows how to integrate IFML with other OMG standards including UML, BPMN, CWM, SoaML and SysML". Its sections 2.3, "Role of IFML in the Development Process", and 12.3, "IFML Models Integration with Other System Modeling Perspectives", were not readable

## Platform independence

- The problem IFML answers: the range of devices and platforms "is not accompanied by the advent of an adequate approach for creating a Platform Independent Model (PIM) that can be used to express the interaction design decisions independently of the implementation platform"
- "The Interaction Flow Modeling Language (IFML) supports the platform independent description of graphical user interfaces for applications accessed or deployed on such systems as desktop computers, laptop computers, PDAs, mobile phones, and tablets."
- The domains on ifml.org: web applications on HTML and HTTP, rich internet applications, mobile, client-server, desktop, embedded human machine interfaces, and "Multichannel and context-aware applications"
- Implementability is a design principle: code generators "can map the PIM into a suitable PSM and ultimately into executable applications for a wide range of technological platforms and access devices"
- Platform concepts enter through extension: "new packages may be introduced containing new constructs, to model platform-independent or platform-specific concepts". Stereotypes can come from Core, from Extensions, "or user provided platform-specific stereotypes"
- Three informative annexes map IFML to a platform
  - Annex C, WPF, for the desktop: one startup window with a frame of pages. First-level containers become pages, sub-containers grids, and XOR containers TabPanels. Landmark containers become hyperlinks in a StackPanel. A List becomes a ListBox, and a Form a grid of TextBoxes and ComboBoxes
  - Annex D, Java Swing, for the desktop: a Window becomes a Window, or a Dialog when it is modal. A sub-container becomes a JPane, and an XOR container a JTabbedPane. A List becomes a JList, Details a JTable, and a Form a JPane of text fields and check boxes. Select and submit events get a JButton. Landmark containers become a JMenuBar in each window
  - Annex E, HTML, for the web: first-level containers become pages, sub-containers DIVs, and navigation flows A elements. Forms become FORM and INPUT, Details UL and LI, and a List a TABLE, with a column of links when it has an OnSelectEvent. Landmark containers become a DIV of links on every page
- The specification has no mapping for mobile. The book has sections 7.3, "Mobile Extensions", 7.4, "Multiscreen Extensions", and 10.4, "Implementation of the Front End for Mobile Applications". Brambilla's slides model camera controls and NFC on a mobile device. IFMLEdit.org, an open-source editor, generates "mobile applications via Cordova or Flutter" (Wikipedia)

## What was checked

- Read in full, as text extracted from the PDF: the specification, clauses 1 to 11 and Annexes A to E. Its figures, the notation column of Table 7.1, the stereotype diagrams of the UML profile, and the QVT mapping of clause 10.6 are images and were not seen
- The first sentence of 7.2 is cut in the PDF itself; the text starts at "Internet application (RIA)"
- Where the concept list (7.4) and the class definitions (8.3, 8.4) word a concept differently, both are quoted. Two places where the specification disagrees with itself are noted above: the direction of a parameter binding, and an XOR container without a default
- The book: only its description and table of contents, from the publisher and from ifml.org. Its chapters on the development process, on context and viewpoints, and on mobile were not read
- Brambilla's slides of December 2013 predate version 1.0 and are a talk, not the standard. They are used for what the specification does not say: where IFML stands next to use cases and processes. Only their text was read, not their diagrams
- The GMail and bookstore example PDFs linked from ifml.org were not read; Annexes A and B of the specification model an e-mail application and an online bookstore
