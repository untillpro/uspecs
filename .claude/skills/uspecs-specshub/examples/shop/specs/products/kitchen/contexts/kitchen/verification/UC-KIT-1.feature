Feature: Prepare a ticket

  @SC-1 @approved @implemented @UC-KIT-1-main @UC-KIT-1-R1
  Scenario: The cook prepares the oldest ticket first
    Given a guest at table 4 placed an order, and then a guest at table 7
    When the cook looks at the kitchen screen
    And marks the ticket at the top of the queue ready
    Then the ticket of table 4 is ready
    And only the ticket of table 7 is in the queue

  @SC-2 @approved @implemented @UC-KIT-1-1a
  Scenario: The queue is marked out of date when the server can't be reached
    Given the kitchen screen shows a queue, and the server can't be reached
    When the kitchen screen refreshes the queue
    Then it still shows the last queue, marked as not up to date
