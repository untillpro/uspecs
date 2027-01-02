Feature: Work by a prompt

  @SC-175 @approved @manual @UC-22-main
  Scenario: A prompt is done
    Given the hub shop, whose specification says that a bill is rounded to 5 cents, and whose code rounds it to 10
    When the product team asks the coding agent to fix the rounding of the bill
    Then the code rounds the bill to 5 cents, and its test says so
    And the specification is as it was
    And the coding agent shows what it has updated, and which checks have passed
    And nothing is committed before the team asks for it

  @SC-176 @approved @UC-22-2a
  Scenario: Large work goes on by the prompt
    Given a prompt that needs work in three repositories
    When the coding agent suggests to start a change, and the product team wants to go on by the prompt
    Then the coding agent does the work, with no folder of a change

  @SC-177 @approved @UC-22-2b
  Scenario: What is not decided is asked
    Given a prompt for a gift card, and no word in the specification on whether it pays a tip
    When the coding agent finds that it has to know this
    Then it proposes an answer, and asks the product team
    And it goes on by what they have decided

  @SC-178 @approved @UC-22-2c
  Scenario: Large work becomes a change
    Given a prompt that needs work in three repositories
    When the coding agent suggests to start a change, and the product team agrees
    Then the change is started, and nothing is done by the prompt

  @SC-179 @approved @UC-22-4a
  Scenario: A check that fails is corrected
    Given a prompt whose code is written, and a test that fails by it
    When the coding agent runs the tests and the checks
    Then it corrects the code, and runs them again until they pass

  @SC-180 @approved @UC-22-4b
  Scenario: A check that cannot pass is told
    Given a prompt whose code is written, and a test that needs a server that is down
    When the coding agent cannot make the test pass
    Then it tells the product team which test fails, and why
    And it does not say that the work is done

  @SC-181 @approved @UC-22-6a
  Scenario: The team wants something different
    Given the result of a prompt that the coding agent has shown
    When the product team says what is to be different
    Then the coding agent updates it, checks it again, and shows it again
