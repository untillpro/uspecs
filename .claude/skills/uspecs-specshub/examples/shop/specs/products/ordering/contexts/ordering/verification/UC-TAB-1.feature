Feature: Order to the open tab

  @SC-1 @approved @verified @UC-TAB-1-main @UC-TAB-1-R1
  Scenario: A table guest orders on the open tab
    Given a table with a QR code, and an open tab in the POS
    When the table guest scans the QR code and places an order
    Then the order is on the open tab of the table, as eat-in
    And the guest sees the POS order number

  @SC-2 @approved @verified @UC-TAB-1-5a
  Scenario: Ordering is unavailable when the POS can't be reached
    Given the POS can't be reached
    When the table guest places an order
    Then the guest sees that ordering is unavailable
