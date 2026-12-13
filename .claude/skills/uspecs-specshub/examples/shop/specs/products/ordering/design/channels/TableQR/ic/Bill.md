# Bill

Where the guest reads the bill of the table, live from the POS, adds a tip, and pays what is outstanding.

- upstreams: [ProductManagement]
- status: proposed
- supports: [UC-TAB-2-1], [UC-TAB-2-2], [UC-TAB-3-2], [UC-TAB-3-3]
- leads_to: [`TableQR/Menu`]

## Drawing

### Open

```html
<tqr-frame venue="Café Lumen" table="12">
  <tqr-bill-lines lines="Flat white | 2 | 6.80 | ; Croissant | 2 | 5.60 | ; Orange juice | 1 | 4.20 |" total="16.60" paid="0.00" outstanding="16.60"></tqr-bill-lines>
  <tqr-tip-chooser presets="5%, 10%, 15%" chosen="10%"></tqr-tip-chooser>
  <primary-button label="Pay 18.26"></primary-button>
</tqr-frame>
```

### Partly paid by another guest

```html
<tqr-frame venue="Café Lumen" table="12">
  <tqr-bill-lines lines="Flat white | 2 | 6.80 | 1 of 2 paid; Croissant | 2 | 5.60 | ; Orange juice | 1 | 4.20 |" total="16.60" paid="3.40" outstanding="13.20"></tqr-bill-lines>
  <tqr-tip-chooser presets="5%, 10%, 15%" chosen="10%"></tqr-tip-chooser>
  <primary-button label="Pay 14.52"></primary-button>
</tqr-frame>
```

## Parts

- [`TableQR/BillLines`]: the bill of the table, read live from the POS, [UC-TAB-2-2]; shows [`BillLine`].(article, quantity, price, paid_pieces), [`Bill`].(running_total, paid, outstanding)
- [`TableQR/TipChooser`]: adds a tip to the payment, [UC-TAB-3-3]; shows [`Tip`].(amount, basis)
- [`shop/PrimaryButton`]: pays the full outstanding amount, with the tip, [UC-TAB-3-2]

[ProductManagement]: ../../../../origins/ProductManagement.md
[UC-TAB-2-1]: ../../../../contexts/payment/uc/UC-TAB-2.md
[UC-TAB-2-2]: ../../../../contexts/payment/uc/UC-TAB-2.md
[UC-TAB-3-2]: ../../../../contexts/payment/uc/UC-TAB-3.md
[UC-TAB-3-3]: ../../../../contexts/payment/uc/UC-TAB-3.md
[`TableQR/Menu`]: Menu.md
[`BillLine`]: ../../../../contexts/payment/model/BillLine.md
[`Bill`]: ../../../../contexts/payment/model/Bill.md
[`Tip`]: ../../../../contexts/payment/model/Tip.md
