# SysML

SysML is the OMG's modeling language for model-based systems engineering (MBSE). It covers whole systems: hardware, software, people and procedures. Two generations are in use today. v1.x is a UML profile; OMG approved SysML 2.0 for final adoption on July 21, 2025, and the formal version is dated September 2025, after v1.7 in June 2024.

Refs:

- https://claude.ai/chat/636899c3-67c6-41b1-895e-d0b4902bc1d1

## The four pillars

| Pillar       | Question it answers                       | Main constructs                                          |
|--------------|-------------------------------------------|----------------------------------------------------------|
| Requirements | What must the system do?                  | Requirement, satisfy, verify, derive, refine, trace      |
| Structure    | What is it made of, and how is it wired?  | Block (part def in v2), part, port, connector, interface |
| Behavior     | How does it act over time?                | Activity/action, state machine, sequence, use case       |
| Parametrics  | Which equations constrain its properties? | Constraint block, constraint property, binding connector |

Allocation runs across all four. It maps functions to components, logical elements to physical ones, and software to hardware.

## SysML v1 diagrams (9)

| Category      | Diagram                | Purpose                                                | Relation to UML              |
|---------------|------------------------|--------------------------------------------------------|------------------------------|
| Structure     | Block definition (BDD) | Types, composition, generalization                     | Modified class diagram       |
| Structure     | Internal block (IBD)   | Parts, ports, connectors and item flows inside a block | Modified composite structure |
| Structure     | Package                | Model organization                                     | Same                         |
| Structure     | Parametric             | Equations bound to value properties                    | New                          |
| Behavior      | Activity               | Control and object flow, swimlanes for allocation      | Modified                     |
| Behavior      | Sequence               | Message exchange between parts                         | Same                         |
| Behavior      | State machine          | Event-driven modes and states                          | Same                         |
| Behavior      | Use case               | Actors and goals                                       | Same                         |
| Cross-cutting | Requirement            | Requirement hierarchy and traceability                 | New                          |

## Core structural concepts

| Concept            | Meaning                                                      | Software analogy       |
|--------------------|--------------------------------------------------------------|------------------------|
| Block              | Modular unit of structure (system, component, fluid, person) | Class or type          |
| Part property      | Owned use of a block inside a context                        | Composed field         |
| Reference property | Non-owned link to another part                               | Reference or pointer   |
| Value property     | Quantity typed by a value type, with units                   | Typed field with units |
| Port               | Interaction point on a boundary (full or proxy in v1.3+)     | Interface endpoint     |
| Interface block    | What a port exposes or accepts                               | Protocol or contract   |
| Connector          | Link between parts or ports in a given context               | Wiring or binding      |
| Item flow          | What moves across a connector: data, energy, matter          | Message payload        |

## Requirement relationships

| Relationship | Direction                    | Meaning                                         |
|--------------|------------------------------|-------------------------------------------------|
| Containment  | Parent → child               | Decomposition                                   |
| deriveReqt   | Derived → source             | Comes out of analysis of the source requirement |
| satisfy      | Design element → requirement | The design claims to meet it                    |
| verify       | Test case → requirement      | The test shows it is met                        |
| refine       | Element → requirement        | Makes it more precise (for example, a use case) |
| trace        | Any → any                    | Loose dependency                                |

## What changes in SysML v2

| Aspect       | v1                                                            | v2                                                                                                                                      |
|--------------|---------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------|
| Foundation   | UML profile                                                   | Built on the Kernel Modeling Language (KerML) instead of UML                                                                            |
| Semantics    | Often defined in English rather than in a precise formal form | Formal semantics plus an expression language                                                                                            |
| Notation     | Graphical only, XMI interchange                               | Textual and graphical, both normative                                                                                                   |
| Core pattern | Block/part, uneven across element kinds                       | The same definition/usage pair everywhere: `part def`/`part`, `port def`/`port`, `action def`/`action`, `requirement def`/`requirement` |
| Interchange  | Tool-specific XMI                                             | Standard Systems Modeling API and services (REST)                                                                                       |
| Variability  | Not built in                                                  | `variation`/`variant` are built in                                                                                                      |
| Views        | The diagram tends to be the model                             | A view is a query over the model, and a diagram is one way to render it                                                                 |

A minimal v2 textual model:

```sysml
package VehicleModel {
    private import ISQ::*;
    private import SI::*;

    item def Fuel;

    port def FuelPort {
        out item fuel : Fuel;
    }

    part def FuelTank {
        port fuelOut : FuelPort;
    }

    part def Engine {
        attribute power : PowerValue;
        port fuelIn : ~FuelPort;   // conjugated port
    }

    part def Vehicle {
        attribute mass : MassValue;
        part tank : FuelTank;
        part engine : Engine;
        connect tank.fuelOut to engine.fuelIn;
    }

    requirement def MassLimit {
        subject vehicle : Vehicle;
        require constraint { vehicle.mass <= 1500 [kg] }
    }

    part myCar : Vehicle;
    requirement massReq : MassLimit;
    satisfy massReq by myCar;
}
```

## Mental model for software engineers

- Definition/usage is like a type and an instance in context, except that a usage can redefine or narrow features locally
- Ports and interfaces work like typed API contracts, and conjugation (`~`) flips in and out, like the client and server sides
- Allocation and satisfy/verify links give you a traceable chain from requirement to design to test
- v2's text notation means models can live in git and be diffed, reviewed and checked in CI like code
- For v2 tooling, the OMG release repository has the spec documents, example models, the model library and install instructions for the Pilot Implementation editors
