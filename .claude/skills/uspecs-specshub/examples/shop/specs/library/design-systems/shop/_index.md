# Design system

What the UI channels of the products of the shop share, ordering and kitchen, whose channel designs name it: their foundations, their tokens, with the values of each channel, and the components they share.

- type: HTMLDesignSystem
- themes: light, dark
- layouts: phone 390x844, tablet 820x1180

- Colour: warm neutral grounds, one accent for the one main action of a screen, and the muted text for what is secondary; every pair of text and ground holds 4.5:1
- Type: the system face of the phone, one size for what is read, a smaller one for what is secondary, and the prices in tabular figures
- Space: steps of 4 px; a row that a finger taps is 44 px high at least
- Shape: small corners on the controls, a larger one on the sheet of the screen
- Icons: none in the example
- Components: the primary button is shared, a role that every channel has; the components that the QR app alone draws are in the extension of this design system for its channel, `TableQR/ds/`
- Profiles: `TableQR`, of ordering, one column on the guest's own phone, read at arm's length and tapped with a thumb, with the values of the base; `KitchenScreen`, of kitchen, the screen on the wall of the kitchen, read from a step away, the screen wide

## Contents

- [tokens.resolver.json](tokens.resolver.json): the tokens, in the Design Tokens Format, with the values of each profile
- [tokens.css](tokens.css): the tokens as CSS custom properties, a set per profile, written by the checker
- [components.css](components.css): the styles of the components, by their tags, with values from the tokens only, written by the checker from the parts in components/
- [components.js](components.js): the custom element of each component, a classic script, written by the checker from the parts in components/
- [Components](components/_index.md): A component is a reusable part of the screens of the channels, drawn by a custom element and styled from the tokens
