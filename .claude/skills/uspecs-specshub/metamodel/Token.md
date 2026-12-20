# Token

A named value of the design, such as a colour, a size, or a font, which the styles of the components take in place of a value of their own: a design token, "the single source of truth to name and store a design decision", as the Design Tokens Community Group of the W3C defines it. The tokens are in `tokens.resolver.json` of the design system, a resolver document of the Design Tokens Format 2025.10, bundled into one file, see [UIDesignSystem](UIDesignSystem.md):

- The set `base` holds every token, inline, in groups as the format writes them: a token is an object with `$value`, its `$type` its own or that of a group above it, and its `$description`, what it is for
- The modifier `profile` has a context per channel that draws with the design system, a [UIChannelDesign](UIChannelDesign.md) that names it, named by its ID, e.g. `TableQR`, with the tokens whose values differ in that channel, each with its `$value` only: a profile; a channel whose values are those of the base has an empty context
- The modifier `theme`, when the design system names themes, `- themes:` of its `_index.md`, has a context per theme that it names, e.g. `light` and `dark`, with the values that differ in that theme; and the modifier `layout`, when it names layouts, a context per layout, e.g. `tablet` and `phone`, with the values that differ on that kind of device, such as the width of a tile
- `resolutionOrder` is the base, then `profile`, then `theme`, then `layout`, those that there are, so that a value of a later modifier wins

```json
{
  "$schema": "https://www.designtokens.org/schemas/2025.10/resolver.json",
  "name": "ds",
  "version": "2025.10",
  "sets": {
    "base": {
      "sources": [
        {
          "color": {
            "$type": "color",
            "text": { "$value": { "colorSpace": "srgb", "components": [0.161, 0.149, 0.122], "hex": "#29261f" }, "$description": "The text of the content" }
          },
          "size": {
            "$type": "dimension",
            "row": { "$value": { "value": 44, "unit": "px" }, "$description": "The height of a row that a finger taps" }
          }
        }
      ]
    }
  },
  "modifiers": {
    "profile": {
      "contexts": {
        "TableQR": [{}],
        "Kiosk": [{ "size": { "row": { "$value": { "value": 64, "unit": "px" } } } }]
      },
      "default": "TableQR"
    },
    "theme": {
      "contexts": {
        "light": [{}],
        "dark": [{ "color": { "text": { "$value": { "colorSpace": "srgb", "components": [0.925, 0.914, 0.882], "hex": "#ece9e1" } } } }]
      },
      "default": "light"
    }
  },
  "resolutionOrder": [{ "$ref": "#/sets/base" }, { "$ref": "#/modifiers/profile" }, { "$ref": "#/modifiers/theme" }]
}
```

The checker writes `tokens.css` from it: a custom property per token, named by its path, its groups and its name joined by `-`, e.g. `--color-text`, in `:root`; then the values of each context, in the order of `resolutionOrder`, in `[data-profile="<channel>"]`, `[data-theme="<theme>"]`, and `[data-layout="<layout>"]`, which the pages of a channel set on `<html>`; an alias, e.g. `{color.text}`, is `var(--color-text)`. A value of a theme holds in every channel that has that theme.

## Fields

| Field                | Written | Meaning                                                                                                                                                                                                                 |
| -------------------- | ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `name`               | key     | Its path in the set `base`: the names of its groups and its own, which have no `{`, `}`, or `.`, and start with no `$`                                                                                                   |
| `value`              | key     | `$value`: its value in the form of its type, or an alias of another token, its path in braces, e.g. `{color.accent}`                                                                                                    |
| `type`               | key     | `$type`: one of the types of the format, `color`, `dimension`, `fontFamily`, `fontWeight`, `duration`, `cubicBezier`, `number`, `strokeStyle`, `border`, `transition`, `shadow`, `gradient`, `typography`; its own, or that of a group above it |
| `description`        | key     | `$description`: what it is for, e.g. "The height of a row that a finger taps"                                                                                                                                           |
| `profiles` (derived) | -       | Its value in each profile, theme, and layout: that of the last context that names it, in the order of `resolutionOrder`, or its `$value` where none does                                                                |

## Rules

### Token-BR-1: `tokens.resolver.json` is a resolver document of the Design Tokens Format

`tokens.resolver.json` is a resolver document of the Design Tokens Format 2025.10, bundled: `version` is `2025.10`; the set `base` holds the tokens inline; the modifier `profile` has a context per channel that draws with the design system, named by its ID, and no other, and for a design system of the Library, which several products take, one per channel of each of them that draws with it; the modifier `theme`, if any, a context per theme that the design system names, and the modifier `layout`, if any, a context per layout that it names; there is no other set or modifier; and `resolutionOrder` is the base, then `profile`, `theme`, and `layout`, those that there are.

- checked_by: tool
- violation: a context `QR`, where the channel is `TableQR`; a context `dark` of `theme` that the design system does not name; `"resolutionOrder": [{ "$ref": "#/modifiers/profile" }]`
- fix: a context per channel that draws with the design system, `[{}]` when its values are those of the base; `dark` in `themes` of its `_index.md`, or out of the tokens; the base first in `resolutionOrder`

### Token-BR-2: A token has its type and its purpose

Every token of the set `base` has `$value` in the form of its type, a `$type` of its own or of a group above it, one of the types of the format, and `$description`; no name has `{`, `}`, or `.`, or starts with `$`.

- checked_by: tool
- violation: `"row": { "$value": { "value": 44, "unit": "px" } }` with no type above it and no description; a token named `space.row`
- fix: `"$type": "dimension"` on its group, and `"$description": "The height of a row that a finger taps"`

### Token-BR-3: A context changes values only

A token of a context of `profile`, `theme`, or `layout` has a path of the set `base`, and `$value` only, in the form of the type of that token; an alias names a token of the base.

- checked_by: tool
- violation: `"Kiosk": [{ "space": { "gap": { "$value": … } } }]`, where the base has no `space.gap`; `{color.brand}`, which names no token
- fix: `space.gap` in the base first, with its type and its description; an alias of a token that exists
