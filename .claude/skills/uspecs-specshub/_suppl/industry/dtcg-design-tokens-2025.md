# DTCG Design Tokens, a file format for design tokens

The Design Tokens Community Group (DTCG), a W3C Community Group, publishes a vendor-neutral JSON format for exchanging design tokens between design tools, translation tools, and code. Its main idea: a design decision such as a color or a spacing gets one human-readable name and one typed value in a JSON file, and tools read, alias, and translate it instead of each keeping its own copy. The specification has three modules: Format, Color, and Resolver; the Resolver handles themes and modes. This note is read from version 2025.10, the first stable version, a "Final Community Group Report" of 28 October 2025, published "as a Candidate Recommendation". It "is not a W3C Standard nor is it on the W3C Standards Track", and "This specification is considered stable." It was still the latest stable version in November 2026.

Refs:

- [Technical reports 2025.10](https://www.designtokens.org/TR/2025.10/) -- the index of the three modules
- [Format Module 2025.10](https://www.designtokens.org/TR/2025.10/format/) -- the source of most of this note; tr.designtokens.org/format/ now redirects to the preview draft
- [Color Module 2025.10](https://www.designtokens.org/TR/2025.10/color/)
- [Resolver Module 2025.10](https://www.designtokens.org/TR/2025.10/resolver/) -- themes and modes
- [Technical reports list](https://www.designtokens.org/technical-reports/) -- the versions and their status
- [Preview draft](https://www.designtokens.org/TR/drafts/) -- a "Draft Community Group Report" of 8 September 2026, compared with 2025.10
- [DTCG Glossary](https://www.designtokens.org/glossary/) and [FAQ](https://www.designtokens.org/faq/) -- the definitions for designers and developers
- [Announcement of 2025.10](https://www.w3.org/community/design-tokens/2025/10/28/design-tokens-specification-reaches-first-stable-version/) -- W3C Community Group blog, 28 October 2025
- [JSON Schema of the format](https://www.designtokens.org/schemas/2025.10/format.json) and [of the resolver](https://www.designtokens.org/schemas/2025.10/resolver.json)
- [Issue 210, Native modes and theming support](https://github.com/design-tokens/community-group/issues/210) and [issue 348, First-Class Mode Support with `$modes` Array](https://github.com/design-tokens/community-group/issues/348) -- the per-token modes proposals
- [Style Dictionary and DTCG](https://styledictionary.com/info/dtcg/), [its issue 1590, Support for DTCG v2025.10](https://github.com/style-dictionary/style-dictionary/issues/1590), and [its multi-brand multi-platform example](https://github.com/style-dictionary/style-dictionary/tree/main/examples/advanced/multi-brand-multi-platform)
- [Tokens Studio, Themes](https://docs.tokens.studio/manage-themes/themes-overview) and [sd-transforms, Theming](https://github.com/tokens-studio/sd-transforms#theming)
- [Terrazzo, Resolvers & Theming](https://github.com/terrazzoapp/terrazzo/blob/main/www/src/pages/docs/guides/resolvers.md) and [its legacy Modes guide](https://github.com/terrazzoapp/terrazzo/blob/main/www/src/pages/docs/0.x/guides/modes.md) -- read in the repository, as terrazzo.app renders in the browser only

## What a design token is

- The format's terminology, aimed at implementers: "A (Design) Token is information associated with a human readable name, at minimum a name/value pair."
  - Its examples: `color-text-primary: #000000;` and `font-size-heading-level-1: 44px;`
  - "The name may be associated with additional Token Properties."
- Token Properties: "Information associated with a token name.", such as Value, Type, and Description. "Additional metadata may be added by tools and design systems to extend the format as needed."
- The glossary, for designers and developers: a design token is "The single source of truth to name and store a design decision, distributed so teams can use it across design tools and coding languages."
- The introduction of the format: "Design tokens are a methodology for expressing design decisions in a platform-agnostic way so that they can be shared across different disciplines, tools, and technologies. They help establish a common vocabulary across organizations."
- A composite token is "A design token whose value is made up of multiple, named child values. Composite tokens are useful for closely related style properties that are always applied together."
- The aim of the format is "to facilitate better interoperability between tools and thus lower the work design system teams need to do to integrate them by defining a standard file format for expressing design token data."
- The tools it names
  - A design tool "is a tool for visual design creation and editing."
  - "Design token translation tools translate token data from one format to another.", such as Style Dictionary and Terrazzo
  - A documentation tool "is a tool for documenting design tokens usage."

## Design system and design decision

- Neither term has its own entry in the glossary or in the terminology of the modules
- "Design decision" appears inside other definitions
  - The glossary defines Name as "A label assigned to a design decision."
  - And Value as "A context-specific value assigned to a design token name."
  - The Color module says "Component-specific tokens provide design decisions at the component level and improve the separation of concerns in your token architecture."
- "Design system" appears in the abstract of the index: "Design tokens are indivisible pieces of a design system such as colors, spacing, typography scale."
- The FAQ says the format "defines the format for token exchange while leaving organizational strategy to design system teams."
- The Color module names three categories of tokens, in a non-normative section: base ("Base tokens are the lowest level tokens."), alias, and component tokens, which "commonly refer to alias tokens"

## The file

- "Design token files are JSON (https://www.json.org/) files that adhere to the structure described in this specification."
- Media type: `application/design-tokens+json` "SHOULD be used for design token files"
  - Files "MAY be served using the JSON media type: `application/json`"
  - "Tools that can open design token files MUST support both media types."
- File extensions recommended by the spec: `.tokens` and `.tokens.json`
  - `.tokens` "is more succinct", while `.tokens.json` "might be useful to make design token files open in users' preferred JSON editors"
  - "Tools that can save design token files SHOULD append one of the recommended file extensions to the filename when saving."
- The DTCG site publishes a JSON Schema for 2025.10 at `https://www.designtokens.org/schemas/2025.10/format.json`. A file may point to it with a root `$schema`, but the schema itself says "$schema is not part of the official DTCG specification."

## A token and its properties

- "An object with a `$value` property is a token." The parent object's key is the token name
- "Name and value are both required.", and "`$value` is the only required property for a token"
- "Token names are case-sensitive", and "Tools MAY display a warning when token names differ only by case."
- `$type`: "Design tokens always have an unambiguous type, so that tools can reliably interpret their value."
  - It "MUST be a plain JSON string", one of the types of the spec, and it "is case-sensitive"
  - It can be set at the group level or at the token level
- `$description`: "A plain text description explaining the token's purpose can be provided via the optional `$description` property."
  - Its value "MUST be a plain JSON string"
  - Tools may show it beside a preview, as an IDE tooltip, or as a comment in generated code
- `$extensions`: "an object where tools MAY add proprietary, user-, team- or vendor-specific data to a design token"
  - Each tool "MUST use a vendor-specific key"; "The reverse domain name notation is recommended for this purpose."
  - "Tools that process design token files MUST preserve any extension data they do not themselves understand."
  - Usage "SHOULD" be restricted "to optional meta-data that is not crucial to understanding that token's value"
  - "The extensions section is not limited to vendors. All token users can add additional data in this section for their own purposes."
- `$deprecated`: "MAY be used to mark a token as deprecated, and optionally explain the reason"
  - `true`: deprecated with no explanation
  - A string: deprecated, and the string is the explanation, which may contain an alias such as `{button.activeBorder}`
  - `false`: "This token is NOT deprecated (may override group defaults)."

A token from the spec, Example 4:

```json
{
  "Button background": {
    "$type": "color",
    "$description": "The background color for buttons in their normal state.",
    "$value": {
      "colorSpace": "srgb",
      "components": [0.467, 0.467, 0.467]
    }
  }
}
```

### Naming rules

- "A token's name MUST be a valid JSON string as defined in [RFC8259]."
- "token and group names MUST NOT begin with the `$` character", because all properties of the format, now and in the future, start with `$`
- Because of the alias syntax, these "MUST NOT be used anywhere in a token or group name"
  - `{` (left curly bracket)
  - `}` (right curly bracket)
  - `.` (period)
- Spaces are allowed: the spec's own examples have tokens named "Button background" and groups named "brand colors"
- A token is identified by its path: "Token paths are constructed by concatenating group names and token names with periods (`.`)."
  - "Translation tools SHOULD therefore use design tokens' paths as these are unique within a file.", as names can repeat in different groups
  - Its example turns the path `brand.color.acid green` into the Sass variable `$brand-color-acid-green`

## Groups

- Terminology: "A group is a set of tokens belonging to a specific category."
- Structure: "A group is identified as a JSON object that does NOT contain a `$value` property."
  - It may contain child tokens, nested groups, and group properties prefixed with `$`
  - An object with both `$value` and child tokens or groups is invalid, and "Tools MUST report this as an error."
- "Groups are arbitrary and tools SHOULD NOT use them to infer the type or purpose of design tokens."
- Group properties, all optional
  - `$description`: "A plain JSON string describing the group's purpose"
  - `$type`: "Acts as a default type for tokens within the group that do not explicitly declare their own type. Type inheritance applies to nested groups and their tokens unless overridden"
  - `$extends`: "Inherits tokens and properties from another group."
  - `$deprecated`: it "extends to all child tokens within the group unless explicitly overridden"
  - `$extensions`: vendor-specific data, as on a token
- Root token: a group "MAY contain a root token alongside child tokens and nested groups", named `$root`
  - "A root token provides a base value for the group while allowing for variants or extensions."
  - It is referenced as `{color.accent.$root}`; `{color.accent}` "is an invalid token reference (refers to a group, not a token)"
- Group extension: `$extends` "MUST NOT reference a token", and "is syntactic sugar for JSON Schema's `$ref` keyword"
  - It is a deep merge: "Same path = override", "Different paths = merge", and "Complete replacement: When overriding, the entire token definition is replaced (not merged property-by-property)"
  - Circular inheritance chains are invalid
- Empty groups are allowed, as work in progress or to hold only metadata

### Type inheritance

- When a token has no `$type`, its type "MUST be determined as follows"
  - "If the token's value is a reference, then its type is the resolved type of the token being referenced."
  - "Otherwise, if any of the token's parent groups have a `$type` property, then the token's type is inherited from the closest parent group with a `$type` property."
  - "Otherwise, if none of the parent groups have a `$type` property, the token's type cannot be determined and the token MUST be considered invalid."
- "Tools MUST NOT attempt to guess the type of a token by inspecting the contents of its value."
- Precedence, in the processing rules: the token's own `$type`, then the resolved group's `$type` after extension, then the parent groups' `$type` walking up, else the token is invalid

## Aliases and references

- Terminology: "A design token's value can be a reference to another token. The same value can have multiple names or aliases."
- "This spec considers the terms "alias" and "reference" to be synonyms and uses them interchangeably."
- Aliases are useful for "Expressing design choices", "Eliminating repetition of values", "Creating semantic relationships between tokens", and "Maintaining consistency across related values"
- Curly brace syntax, `{group.token}`: it "is specifically designed for referencing complete token values and always resolves to the `$value` property of the target token"
  - Example: `"$value": "{colors.blue}"`
  - It "can ONLY target complete tokens (objects with `$value` properties), not individual properties within token values or arbitrary document locations"
- JSON Pointer syntax, `$ref` (RFC 6901): "Tools implementing this specification MUST support JSON Pointer syntax."
  - A whole token: `"$ref": "#/colors/blue/$value"` is equivalent to `"{colors.blue}"`
  - Part of a value: `{ "$ref": "#/base/blue/$value/components/0" }` inside a `$value`, such as one component of a color, the number or the unit of a dimension, or one property of a typography
  - "Property-level references require JSON Pointer syntax (`$ref`) and cannot be expressed using curly brace syntax."
  - In JSON Pointer, `~` is written `~0` and `/` is written `~1`
- Chains: "Aliases MAY reference other aliases. In this case, tools MUST follow each reference until they find a token with an explicit value."
- Cycles: "References MUST NOT be circular.", and tools "MUST detect and report this as an error affecting all tokens in the circular chain."
- "Tools SHOULD preserve references and therefore only resolve them whenever the actual value needs to be retrieved."
- A composite value can mix explicit sub-values and references; a reference inside an array resolves to one element and does not flatten

## Types

- "This spec defines a number of design-focused types and every design token MUST use one of these types."
- "If no explicit type has been set for a token, tools MUST consider the token invalid and not attempt to infer any other type from the value."
- "the `$type` property is a declaration of what kind of values are permissible for the token", like a declared type in Java or TypeScript

### Simple types

- `color`: "Represents a color in the UI.", defined in the Color module
  - `$value` is an object: `colorSpace` (required), `components` (required, an array of numbers or `"none"`), `alpha` (optional, from 0 to 1, "If omitted, the alpha value of the color MUST be assumed to be 1"), and `hex` (optional, "a fallback value of the color" in "6 digit CSS hex color notation")
  - The color spaces: `srgb`, `srgb-linear`, `hsl`, `hwb`, `lab`, `lch`, `oklab`, `oklch`, `display-p3`, `a98-rgb`, `prophoto-rgb`, `rec2020`, `xyz-d65`, `xyz-d50`
  - The module uses CSS Color Module Level 4 as its reference, and says "It is not an endorsement of CSS as a default implementation for color tokens."
- `dimension`: "an amount of distance in a single dimension in the UI, such as a position, width, height, radius, or thickness"
  - `$value` is `{ "value": <number>, "unit": "px" | "rem" }`; "`$value.unit` may only be `"px"` or `"rem"`", and it "is still required even if `$value.value` is `0`"
  - px "Represents an idealized pixel on the viewport", `dp` on Android and `pt` on iOS; rem "Represents a multiple of the system's default font size"
- `fontFamily`: "a font name or an array of font names (ordered from most to least preferred)"
- `fontWeight`: a number in the range [1, 1000], or a fixed string alias such as `thin` (100), `normal` or `regular` (400), `bold` (700), `black` (900)
  - Other strings, "including ones that differ only in case, are invalid and MUST be rejected by tools"
- `duration`: "the length of time in milliseconds an animation or animation cycle takes to complete"; `$value` is `{ "value": <number>, "unit": "ms" | "s" }`
- `cubicBezier`: an array of four numbers `[P1x, P1y, P2x, P2y]`, the x coordinates in [0, 1]
- `number`: "a JSON number value", for example "gradient stop positions or unitless line heights"
- Not yet defined, in a non-normative list: font style, percentage or ratio, and file

### Composite types

- A composite type has a value that "is an object or array ... following a pre-defined structure", and its sub-values "may be explicit values ... or references to other design tokens that have the sub-value's type"
- Groups versus composite tokens: groups are "for arbitrarily grouping tokens for the purposes of naming and/or organization"; composite tokens "are individual design tokens whose values are made up of several sub-values", and only tokens can be referenced
- `strokeStyle`: either a string, one of `solid`, `dashed`, `dotted`, `double`, `groove`, `ridge`, `outset`, `inset`, as in CSS; or an object with `dashArray` (dimensions) and `lineCap` (`round`, `butt`, `square`)
- `border`: `color`, `width` (dimension), `style` (stroke style)
- `transition`: `duration`, `delay` (both durations), `timingFunction` (cubic Bézier)
- `shadow`: one shadow object, or an array of them for layered shadows
  - Each has `color`, `offsetX`, `offsetY`, `blur`, `spread`, and an optional `inset` for an inner shadow
- `gradient`: an array of stops, each with `color` and `position` (a number in [0, 1], clamped). The type of gradient, linear or radial, is not part of the value
- `typography`: `fontFamily`, `fontSize` (dimension), `fontWeight`, `letterSpacing` (dimension), `lineHeight` (number), where the line height "SHOULD be interpreted as a multiplier of the `fontSize`"
- Each composite type still has an open issue in the spec that asks whether it is "fit for purpose"

## Themes and modes: several values for one token

- The Format module has no themes and no modes: a token has exactly one `$value`, and no property holds a value per theme, mode, brand, or platform
- The Resolver module is the DTCG answer, stable at 2025.10 like the format
  - Abstract: "This specification extends the format and describes a method to work with design tokens in multiple contexts (such as “light mode” and “dark mode” color themes)."
  - Its cases: "Theming, such as light mode, dark mode, and high contrast color modes", "Sizing, such as mobile (small), tablet (medium), desktop (large)", and "Accessibility mode, such as reduced motion, colorblindness, etc."
  - The problem: "these alternate contexts are susceptible to combinatorial explosion, making storage and management unwieldy."
  - The answer: "a mechanism for deduplicating all repeat values of tokens across all contexts as well as enumerating all permutations of contexts."
- The announcement of 2025.10 lists "Theming and multi-brand support" as new, to "manage light/dark modes, accessibility variants, and brand themes without file duplication"

### The resolver document

- A separate JSON file: "Users SHOULD use the `.resolver.json` file extension to name resolver documents.", served as `application/json`
- Root properties: `name`, `version` (required; it "MUST be `2025.10`"), `description`, `sets`, `modifiers`, `resolutionOrder` (required), and an optional `$schema`
- Set: "A set is a collection of design tokens in DTCG format."
  - It has a `sources` array of reference objects to token files, inline tokens, or both
  - "if a token is declared multiple times, the last occurrence in the array will be the final value"
- Modifier: "A modifier is similar to a set, but allows for conditional inclusion via the contexts map."
  - "A modifier MUST declare a `contexts` map of a `string` value to an array of token sources."
  - "A modifier SHOULD have two or more `contexts`, since one is the equivalent of a set."
  - "A modifier MAY declare a `default` value that MUST match one of the keys in `contexts`."
  - A modifier may reference a set, but "MUST NOT reference any other modifier"
- Resolution order: "The `resolutionOrder` key is an array of sets and modifiers ordered to produce the final result of tokens. The order is significant, with tokens later in the array overriding any tokens that came before them, in case of conflict."
- Input: "The term “input” refers to any selection of context values passed to the tool.", such as `{ "theme": "dark", "size": "mobile" }`
  - "Inputs MUST have strings as their values." and "Inputs SHOULD be case-insensitive."
  - A modifier with no `default` must get a value in the input, or the tool throws an error
- Resolution, in four stages: input validation, ordering, aliases, and the result
  - Ordering picks, for each modifier, "only the `context` that matches the input"; "The final result will be a tokens structure that behaves the same as if it were one source to begin with."
  - "Aliases MUST NOT be resolved until this step.", so an alias in a shared set points to whichever context supplied the target
- Glossary terms: a Resolution is "A single possible permutation of a resolver document. Each resolution maps to a specific input and produces a final set of tokens and token values."; the number of resolutions is "the product of all `contexts` across all modifiers"
- Orthogonality, non-normative: "A trait describing two or more contexts that each operate on exclusive tokens, i.e. do not overlap."; "Making modifiers orthogonal as much as possible reduces cognitive load and reduces user error."
- Bundling, non-normative: "“Bundling” refers to the process by which a resolver document may be reduced down into a single file.", by inlining the token files into the contexts, or by putting them under `$defs`, which tools may ignore
- Conformance: tools must validate inputs, resolve aliases, and "Preserve Token Properties: Maintain additional token properties (e.g., $extensions) throughout the resolution process."

A modifier from the spec, Example 3:

```json
{
  "$schema": "https://www.designtokens.org/schemas/2025.10/resolver.json",
  "modifiers": {
    "theme": {
      "description": "Color theme",
      "contexts": {
        "light": [{ "$ref": "theme/light.json" }],
        "lightHighContrast": [
          { "$ref": "theme/light.json" },
          { "$ref": "theme/dark-high-contrast.json" }
        ],
        "dark": [{ "$ref": "theme/dark.json" }],
        "darkHighContrast": [
          { "$ref": "theme/dark.json" },
          { "$ref": "theme/dark-high-contrast.json" }
        ]
      },
      "default": "light"
    }
  }
}
```

### What this means for one token with several values

- Neither module gives a shape for one token object that holds a value per context
- The shape of the resolver: the token keeps one path, such as `color.bg`, and each context's token source declares that same path with its own `$value`; the shared tokens go in sets, and a modifier picks one context per input
- The output is one token tree per resolution, which a translation tool then writes out, for example as one block of CSS custom properties per context
- The spec does not say whether the properties of an earlier occurrence, such as its `$description`, survive when a later source redeclares the token; its example replaces whole tokens, and group extension in the Format module replaces "the entire token definition"
- The `$root` example of the format names two child tokens `light` and `dark`, but they are not modes. An editor of the spec, answering issue 348: "In this example, `accent.light` and `accent.dark` are NOT variants of one another."
- Per-token modes were proposed and not adopted
  - Issue 210, opened in March 2023 by a Figma team member ("We're currently working on native support for tokens internally here at Figma"), proposed a file-level `$modes` with a `$fallback` per mode, and a `$modes` object on each token beside or instead of `$value`. It is still open, labelled "Theming"; its last comment, by an editor in September 2025, points to the Resolver module
  - Issue 348, November 2025, proposed a `$modes` array of `{ "name", "$value" }` on each token. It was closed in February 2026: "this is core Resolver functionality, we just need tooling (and guides) to catch up."

## What tools do

- Style Dictionary, the translation tool named in the spec
  - "As of version 4, Style Dictionary has first-class support for the DTCG format.", but "the latest format 2025.10 does not have full support yet in Style Dictionary"; "This is a work in progress in v5"
  - Its issue 1590, "Support for DTCG v2025.10", opened in November 2025, is still open. Color and dimension were done, and duration came in v5.7.0 of October 2026; the resolver is not supported in v5.8.0 of 3 November 2026
  - The planned design, discussed there in August and September 2026: "A resolver property as an alternative to source", building every permutation, with the output path from "a function receiving the inputs"
  - Its way to theme today is one build per combination, each with its own list of source files; its multi-brand example says "it's necessary to use a custom build script to process the tokens for each one of the possible brand/platform combinations"
- Tokens Studio, a plugin for Figma
  - "The Themes feature in Tokens Studio allow you to define combinations of Token Sets that are intended to be applied together to style design elements. Under the hood, the Plugin creates a themes configuration file that can be shared with developers and used in code."
  - "Multiple Themes can be applied at the same time to create a matrix of possible concepts that a single design element can be styled with. This is also known as multi-dimensional theming."
  - The file is `$themes.json`: each theme has a `name`, a `group`, and `selectedTokenSets`, mapping each token set to `source`, `enabled`, or `disabled`
  - Its package sd-transforms turns themes into Style Dictionary builds, and `permutateThemes` gives every combination; its README calls it "a best practice to generate standalone output files for each theme combination"
  - The Resolver module grew out of this work: an editor wrote in issue 210 that it "was put together by @mikekamminga of Tokens Studio and many other smart folks"
- Terrazzo, the other translation tool named in the spec
  - "Resolvers are a DTCG standard, and the successor to legacy modes that are only understood by Terrazzo/Cobalt."
  - Its legacy modes put the values per mode in each token: `"$extensions": { "mode": { "light": ..., "dark": ... } }`, beside a default `$value`
  - Its CSS plugin takes a list of `permutations`, each an `input` such as `{ theme: "dark" }` with a wrapper, for example `:root` for light and a `prefers-color-scheme: dark` media query for dark
- The common pattern: one token path, one value per context in separate sources, one generated output per permutation, and consumers reference the token by its path or variable name, never by its context

## What was checked

- Read in full: the Format, Color, and Resolver modules of 2025.10, as HTML from designtokens.org, and the glossary, the FAQ, and the list of technical reports
- Compared: the preview draft of 8 September 2026 against 2025.10, for Format and Resolver. It changes no rule on themes. It makes JSON Pointer support a MUST in section 6.6 too, where 2025.10 says MAY there and MUST in 6.6.2 and 7.1.2, and its example references a whole token as `"$ref": "#/colors/blue"`
- Slips in the 2025.10 examples: two resolver examples write `context` where the rule says `contexts`; one group example uses a `%` unit for a dimension and another a `$type` of `string`, neither defined; the copyright line of every module names the Resolver Module
- The tools are read from their own docs, issues, and release notes, as of November 2026; they change fast
- Not read: the earlier editors' drafts, the GitHub discussion 302 where the resolver was reviewed, and the resolver playground
