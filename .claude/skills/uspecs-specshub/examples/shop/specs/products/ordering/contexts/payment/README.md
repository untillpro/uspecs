# payment

Paying the bill of a table. Every payment runs through the embedded payment of the [`POS`], on the [`PaymentProvider`].

- status: approved
- exposes: [`Bill`]

## Contents

- [Model](model/README.md): the terms of the language of this context, which its use cases act on
- [Use cases](uc/README.md): the use cases of this context, each with what can go wrong
- [Verification](verification/README.md): the Scenarios of the use cases of this context

[`POS`]: ../../actors/POS.md
[`PaymentProvider`]: ../../actors/PaymentProvider.md
[`Bill`]: model/Bill.md
