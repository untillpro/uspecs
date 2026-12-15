Feature: Check the bill

  @SC-3 @approved @implemented @UC-TAB-2-main @R-POS-11
  Scenario: A table guest sees the live bill
    Given a table whose open tab in the POS has 2 colas, 1 of them paid
    When the table guest opens the bill
    Then the guest sees the colas, the running total, and the paid and outstanding amounts

  @SC-4 @approved @UC-TAB-2-2a
  Scenario: The bill is unavailable when the POS can't be reached
    Given the POS can't be reached
    When the table guest opens the bill
    Then the guest sees that the bill is unavailable
