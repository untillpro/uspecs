# Components

A component is a reusable part of the screens of the channels, drawn by a custom element and styled from the tokens.

## Items

| ID                      | Name         | When                                                                    | Tag                | Status   |
| ----------------------- | ------------ | ----------------------------------------------------------------------- | ------------------ | -------- |
| [`TableQR/ArticleTile`] | Article tile | the guest looks for something to order, and may add it at once          | `tqr-article-tile` | proposed |
| [`TableQR/BillLines`]   | Bill lines   | the guest checks what the table ordered, and what of it is still to pay | `tqr-bill-lines`   | proposed |
| [`TableQR/CartLines`]   | Cart lines   | the guest checks what they are about to order, before they place it     | `tqr-cart-lines`   | proposed |
| [`TableQR/Frame`]       | QR app frame | a screen of the channel is drawn, as everything else goes inside it     | `tqr-frame`        | proposed |
| [`TableQR/TipChooser`]  | Tip chooser  | the guest is about to pay, and may want to add a tip                    | `tqr-tip-chooser`  | proposed |

[`TableQR/ArticleTile`]: ArticleTile.md
[`TableQR/BillLines`]: BillLines.md
[`TableQR/CartLines`]: CartLines.md
[`TableQR/Frame`]: Frame.md
[`TableQR/TipChooser`]: TipChooser.md
