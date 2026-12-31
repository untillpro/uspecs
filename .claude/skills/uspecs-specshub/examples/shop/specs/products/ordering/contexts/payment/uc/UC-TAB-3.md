# UC-TAB-3: Settle the bill

- upstreams:
  - [G-5]
  - [PRD]
    - part: R-QR-9, R-QR-10, R-QR-11
- status: proposed
- applies_when:
  - [`ordering/QRCode`].features has `CheckBill`
  - [`ordering/QRCode`].features has `Payment`
- primary_actor: [`TableGuest`]
- channels: [`TableQR`], [`PaymentWebhook`]
- precondition: The [`TableGuest`] has scanned the [`ordering/QRCode`] of the table
- success_guarantee: The [`Payment`] and the [`Tip`] are recorded against the [`Bill`], and the [`POS`] shows the right outstanding amount
- minimal_guarantee: No guest is charged twice, and the [`Bill`] is never overpaid

## main

1. [UC-TAB-2] Check the bill
2. [`TableGuest`] chooses to pay the full outstanding amount
   - channels: [`TableQR`]
3. [`TableGuest`] adds an optional [`Tip`], a preset percentage or a custom amount
   - channels: [`TableQR`]
4. [`TableGuest`] starts the [`Payment`] in the bank app that opens ([R-PAY-6], [KB-2])
   - channels: [`TableQR`]
   - outcomes: new [`Payment`] `Started`
5. [`TableGuest`] returns to the app
   - channels: [`TableQR`]
6. System writes the [`Payment`] to the [`Bill`] in the [`POS`], with the [`Tip`] in field EFT Tips ([R-POS-12], [R-POS-15], [R-POS-14])
7. System shows a confirmation and a [`Receipt`] ([UC-TAB-3-R1], [UC-TAB-3-R2])
   - channels: [`TableQR`]

- ending: success

## 2a. The guest pays an equal share

1. [`TableGuest`] chooses the number of payers
   - channels: [`TableQR`]
2. System shows the [`Share`] of each payer, and the paid and remaining amounts in real time
   - channels: [`TableQR`]

- ending: back
- back_to: 3

## 3a. The venue lets no guest tip

1. System leaves the tip out, and the guest pays the amount alone
   - channels: [`TableQR`]

- applies_when: [`ordering/QRCode`].tips is `false`
- ending: back
- back_to: 4

## 4a. The bank declines the payment

1. System sets the [`Payment`] to `Declined`, and shows that it failed
   - channels: [`TableQR`]
   - outcomes: [`Payment`] `Declined`

- ending: fail

> [!CAUTION]
> **Q-1**: can the guest retry at the table?
> - owner: [ProductManagement]
> - kind: gap
> - severity: high
> - quote: step 4a1, "System sets the [`Payment`] to `Declined`, and shows that it failed"
> - problem: nothing says what follows when the bank declines the payment of a guest at the table; PRD 1.0 says it for the kiosk only
> - proposed: yes, up to three times, as at the kiosk

## 4b. The guest cancels the payment

1. System sets the [`Payment`] to `Cancelled`, and shows it
   - channels: [`TableQR`]
   - outcomes: [`Payment`] `Cancelled`

- ending: fail

## 5a. The guest does not return to the app ([R-PAY-7])

1. [`PaymentProvider`] confirms the [`Payment`] through the [`PaymentWebhook`]
   - outcomes: [`Payment`] `Succeeded`

- ending: back
- back_to: 6

## 6a. Another guest paid in the meantime ([BR-10])

1. System shows the new outstanding amount from the [`POS`] ([R-POS-13])
   - channels: [`TableQR`]

- ending: back
- back_to: 2

## 6b. In Austria, the payment is signed

1. System has the [`Payment`] signed by the [`FiscalDevice`]

- applies_in: [`Market`] `Austria`
- ending: back
- back_to: 6

## *a. The guest pays the waiter or a payment terminal instead

1. [`TableGuest`] pays outside the app, as a normal payment in the [`POS`]

- ending: fail

## Requirements

### UC-TAB-3-R1: Receipt options

The receipt is on screen, as a QR code to a hosted receipt, and optionally by email.

- upstreams:
  - [PRD]
    - part: R-QR-13
- status: proposed

The options, after an online payment, see [the terms of payment](../../../glossary.md#payment):

- On screen: the receipt, right after the payment
- QR code: a code that opens the hosted receipt, on the phone of the guest or on another
- Email: the receipt, sent to the address that the guest gives, if any, see [UC-TAB-3-R2]

### UC-TAB-3-R2: Email for the receipt only

The guest's email address is used only to send the receipt.

- upstreams:
  - [GDPR]
    - part: Art. 5(1)(b)
    - description: Personal data is collected for a specified purpose and not processed further
- status: proposed

So no newsletter and no offer goes to it, as [Article 5 of the GDPR](https://eur-lex.europa.eu/eli/reg/2016/679/oj#art_5) limits personal data to the purpose it is collected for.

[G-5]: ../../../goals/G-5.md
[PRD]: ../../../origins/PRD.md
[`ordering/QRCode`]: ../../ordering/model/QRCode.md
[`TableGuest`]: ../../../actors/TableGuest.md
[`TableQR`]: ../../../channels/TableQR.md
[`PaymentWebhook`]: ../../../channels/PaymentWebhook.md
[`Payment`]: ../model/Payment.md
[`Tip`]: ../model/Tip.md
[`Bill`]: ../model/Bill.md
[`POS`]: ../../../actors/POS.md
[UC-TAB-2]: UC-TAB-2.md
[R-PAY-6]: ../../../normative/R-PAY-6.md
[KB-2]: ../../../knowledge/KB-2.md
[R-POS-12]: ../../../normative/R-POS-12.md
[R-POS-15]: ../../../normative/R-POS-15.md
[R-POS-14]: ../../../normative/R-POS-14.md
[`Receipt`]: ../model/Receipt.md
[UC-TAB-3-R1]: #uc-tab-3-r1-receipt-options
[UC-TAB-3-R2]: #uc-tab-3-r2-email-for-the-receipt-only
[`Share`]: ../model/Share.md
[ProductManagement]: ../../../origins/ProductManagement.md
[R-PAY-7]: ../../../normative/R-PAY-7.md
[`PaymentProvider`]: ../../../actors/PaymentProvider.md
[BR-10]: ../../../normative/BR-10.md
[R-POS-13]: ../../../normative/R-POS-13.md
[`FiscalDevice`]: ../../../actors/FiscalDevice.md
[`Market`]: ../../../variations/Market.md
[GDPR]: ../../../origins/GDPR.md
