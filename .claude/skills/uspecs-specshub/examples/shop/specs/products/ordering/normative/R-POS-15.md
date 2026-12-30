# R-POS-15: Payment confirmed by webhook written back

A payment that only the webhook confirms is written back to the bill in the POS as well, though the guest never returns to the app.

- upstreams:
  - [R-PAY-7]
    - description: what follows once the webhook confirms the payment
  - [R-POS-12]
    - description: the payments whose guest does not return are written back too
- status: approved

[R-PAY-7]: R-PAY-7.md
[R-POS-12]: R-POS-12.md
