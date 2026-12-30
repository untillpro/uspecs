Feature: Settle the bill

  @SC-5 @proposed @UC-TAB-3-main @UC-TAB-3-R1 @R-PAY-6 @R-POS-12 @R-POS-14
  Scenario: A table guest pays the full bill with a tip
    Given a table with an outstanding bill of €40 in the POS
    When the table guest pays the full amount with a tip of 10%
    Then the POS shows the bill as paid, with a tip of €4 in field EFT Tips
    And the guest gets a receipt on screen

  @SC-6 @proposed @UC-TAB-3-2a
  Scenario: Guests split the bill equally
    Given a table with an outstanding bill of €60 in the POS
    When the first of 3 payers pays an equal share
    Then every guest at the table sees €20 paid and €40 remaining

  @SC-7 @proposed @UC-TAB-3-4a
  Scenario: A declined payment leaves the bill unpaid
    Given a table with an outstanding bill in the POS
    When the payment of the table guest is declined
    Then the guest sees that the payment failed
    And the outstanding amount in the POS is unchanged

  @SC-8 @proposed @UC-TAB-3-5a @R-PAY-7 @R-POS-15
  Scenario: The payment is confirmed when the guest does not return
    Given a table guest who has paid in the bank app
    When the guest does not return to the app
    Then the payment is written to the bill in the POS after the webhook of the payment provider

  @SC-9 @proposed @UC-TAB-3-6a @R-POS-13
  Scenario: Another guest paid in the meantime
    Given a table with an outstanding bill of €40 in the POS
    And another guest pays the €40 while the table guest is choosing
    When the table guest pays
    Then the guest sees an outstanding amount of €0, and is not charged
