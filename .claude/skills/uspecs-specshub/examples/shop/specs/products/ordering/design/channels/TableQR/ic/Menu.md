# Menu

Where the guest chooses from the menu of the table, fills the cart, and places it as an order.

- upstreams: [ProductManagement]
- status: proposed
- supports: [UC-TAB-1-2], [UC-TAB-1-3], [UC-TAB-1-4]
- leads_to: [`TableQR/Bill`]

## Drawing

```html
<tqr-frame venue="Café Lumen" table="12">
  <tqr-article-tile name="Flat white" price="3.40"></tqr-article-tile>
  <tqr-article-tile name="Croissant" price="2.80"></tqr-article-tile>
  <tqr-cart-lines lines="Flat white, oat milk | 1; Croissant | 2" total="9.00"></tqr-cart-lines>
  <primary-button label="Place the order"></primary-button>
</tqr-frame>
```

## Parts

- [`TableQR/ArticleTile`]: an article of the menu of the table, which the guest adds to the cart, [UC-TAB-1-2], [UC-TAB-1-3]
- [`TableQR/CartLines`]: the cart so far, [UC-TAB-1-3]; shows [`CartLine`].(article, options, quantity), [`Cart`].total
- [`shop/PrimaryButton`]: places the cart as an order, [UC-TAB-1-4]

[ProductManagement]: ../../../../origins/ProductManagement.md
[UC-TAB-1-2]: ../../../../contexts/ordering/uc/UC-TAB-1.md
[UC-TAB-1-3]: ../../../../contexts/ordering/uc/UC-TAB-1.md
[UC-TAB-1-4]: ../../../../contexts/ordering/uc/UC-TAB-1.md
[`TableQR/Bill`]: Bill.md
[`CartLine`]: ../../../../contexts/ordering/model/CartLine.md
[`Cart`]: ../../../../contexts/ordering/model/Cart.md
