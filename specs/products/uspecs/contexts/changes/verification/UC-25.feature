Feature: Implement a change

  @SC-159 @approved @UC-25-R1
  Scenario Outline: What is not so in a plan is found
    Given the plan plan-shop.md of the change shop-142-gift-cards, where <what is wrong>
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports one error, in <file>, and exits with 1

    Examples:
      | what is wrong                                                        | file                            |
      | a line says aply in place of apply                                   | plan-shop-checks-code-shop-api.md |
      | the section hub checks stands before the section code                | plan-shop.md                    |
      | scenario:shop:SC-99 is no Scenario of shop                           | plan-shop.md                    |
      | a rule in a list of checks has the name of another                   | plan-shop-checks-code-shop-api.md |
      | a line of a list of checks has no apply                              | plan-shop-checks-code-shop-api.md |
      | the line of a list of checks is marked, and a box of the list is not | plan-shop.md                    |
      | question 2 is marked in the plan, and open in questions.md           | plan-shop.md                    |

  @SC-160 @approved @Plan-BR-1 @UC-25-R1
  Scenario: A repository that no code of the plan is in is found
    Given the plan plan-shop.md of the change shop-142-gift-cards, which changes the code of the project shop-api alone, and names the repositories of shop, shop-api, and shop-web
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports an error at the line of shop-web under branches

  @SC-161 @approved @CheckResult-BR-1 @UC-25-R1
  Scenario: A box of the tool that is marked by hand is found
    Given the plan plan-shop.md of the change shop-142-gift-cards, whose line Tool checks of the code of shop-api is marked, with no code of the files
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports an error at that line, which says that the tool has not marked it

  @SC-162 @approved @CheckResult-BR-1 @UC-25-R1
  Scenario: A person accepts a check that fails
    Given the plan plan-shop.md of the change shop-142-gift-cards, whose line Tool checks of the code of shop-api is marked, with the result accepted by Jane, the test server is down
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports 0 errors

  @SC-163 @approved @CheckResult-BR-2 @UC-25-R1
  Scenario: A file that is changed after its check is found
    Given the plan plan-shop.md of the change shop-142-gift-cards, whose tool checks of the code of shop-api have passed, and which is not committed yet
    And a file of shop-api that was changed after them
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports an error at the line Tool checks of the code of shop-api, which says that its files have changed

  @SC-164 @approved @CheckResult-BR-2 @UC-25-R1
  Scenario: A file that is changed after its part is committed is no error
    Given the plan plan-shop.md of the change shop-142-gift-cards, whose specifications are checked, committed, and marked so
    And a Scenario of shop that was flagged as implemented after that
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports 0 errors

  @SC-165 @approved @UC-25-R1
  Scenario: Nothing is marked after an open review
    Given the plan plan-shop.md of the change shop-142-gift-cards, with an open review of the code of shop-api, and the pull request of shop-api marked as opened after it
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports an error at the line of the pull request, which names the review that is open

  @SC-166 @approved @UC-25-R1
  Scenario: Nothing is merged while a question is open
    Given the plan plan-shop.md of the change shop-142-gift-cards, where the code of shop-api waits for question 2, which is open, and the pull request of shop-web is marked as merged
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports an error at the line of the merge, which names question 2
    And it reports none for the code of shop-web, which is marked as committed

  @SC-167 @approved @UC-25-R2
  Scenario: The checks of a part pass
    Given the plan plan-shop.md of the change shop-142-gift-cards, and the code of shop-api, whose checks pass
    When the coding agent runs uspecs.py plan run on the plan, for code:shop-api
    Then the line Tool checks of the code of shop-api is marked, with a result that has the code of the files
    And no other line of the plan has changed
    And the command exits with 0

  @SC-168 @approved @UC-25-R2
  Scenario: A check of a part fails
    Given the plan plan-shop.md of the change shop-142-gift-cards, whose line Tool checks of the code of shop-api is marked, and a test of shop-api that fails now
    When the coding agent runs uspecs.py plan run on the plan, for code:shop-api
    Then that line is open, with a result that says which check has failed
    And the command exits with 1

  @SC-169 @approved @UC-25-R2
  Scenario: A new component may be missing until its code is written
    Given the plan plan-shop.md of the change shop-142-gift-cards, which has the component GiftCards of shop-api as NEW, and not marked, and the specification of shop-api, which names its folder, and the folder is not there
    When the coding agent runs uspecs.py plan run on the plan, for specifications
    Then the line Tool checks of the specifications is marked
    And the same command for hub reports that the folder of GiftCards is missing

  @SC-170 @approved @Plan-BR-2 @UC-25-R2
  Scenario: The last check runs everything again
    Given the plan plan-shop.md of the change shop-142-gift-cards, whose tool checks are all marked, with the codes of the files as they are, and a test of shop-api that fails
    When the coding agent runs uspecs.py plan run on the plan, for hub
    Then the line Tool checks of the hub is open, with a result that names the test

  @SC-171 @approved @CheckResult-BR-3
  Scenario: The code of the files is the same on every computer
    Given one commit of shop, checked out on Windows with CRLF, in the folder shop-work, and on Linux with LF, in the folder shop
    When uspecs.py plan run computes the code of its specifications on each
    Then both codes are the same

  @SC-172 @approved @CheckResult-BR-3
  Scenario: Work that goes on does not change the code of the plan
    Given the plan plan-shop.md of the change shop-142-gift-cards, whose own tool checks have passed
    And lines of the plan that were marked after that, with their results, and a finding of a review that was added to a list
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports 0 errors

  @SC-173 @approved @UC-25-R3
  Scenario: The items that a change can affect are listed
    Given the plan plan-shop.md of the change shop-142-gift-cards, and the use case shop:UC-4, which the change has updated, and which links the entity Bill, and is linked by the Scenario SC-7
    And the use case shop:UC-9, which has no link with UC-4
    When the coding agent runs uspecs.py plan related on the plan
    Then the command lists Bill and SC-7, each once, with its type, its name, its file, and UC-4 as what brings it in
    And it does not list UC-9
    And the plan and its lists of checks are as they were

  @SC-199 @approved @manual @UC-25-main
  Scenario: A change is implemented
    Given a change, Guests pay by gift card, of the hub shop, discussed, with nothing open, which touches the code of shop-api
    When the product team asks to implement the change, and then to implement the plan that it is shown
    Then the specifications and the code are merged, the hub last
    And the Scenarios that the plan implements are flagged as implemented
    And the branches and the worktrees are deleted
    And the coding agent shows what is done, which checks have passed, and which follow-ups are open

  @SC-200 @approved @UC-25-*a
  Scenario: The team stops the work
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, whose code is half written
    When the product team says to stop
    Then the coding agent leaves everything as it is, and says how far the plan is

  @SC-201 @approved @UC-25-1a
  Scenario: Work goes on where it stopped
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, whose specifications are checked and committed, and whose code is not written
    When the product team asks another coding agent to go on
    Then it begins with the code, and does not check the specifications once more

  @SC-202 @approved @UC-25-2a
  Scenario: An open idea is discussed first
    Given a change, Guests pay by gift card, of the hub shop, with an open idea
    When the product team asks to implement the change
    Then the coding agent proposes what becomes of the idea, and writes no plan before the team has decided

  @SC-203 @approved @UC-25-3a
  Scenario: A change with no code has no plan
    Given a change, Guests pay by gift card, of the hub shop, which touches specifications alone
    When the product team asks to implement the change
    Then the specifications are checked together, and merged by a pull request
    And the change has no plan

  @SC-204 @approved @UC-25-3b
  Scenario: Each hub has its plan
    Given a change that touches the code of the hubs bank and shop
    When the product team asks to implement the change
    Then the change has a plan for bank and one for shop, linked in the order in which they are carried out

  @SC-205 @approved @UC-25-4a
  Scenario: A plan with an error is corrected
    Given a change, Guests pay by gift card, of the hub shop, and a new plan with an error
    When the coding agent checks the plan
    Then it corrects the plan until the check finds no error, and only then shows it

  @SC-206 @approved @UC-25-5a
  Scenario: The review of a plan finds a problem
    Given a change, Guests pay by gift card, of the hub shop, and a new plan that forgets a component
    When the coding agent reviews the plan
    Then the plan has the component, and is checked again, before the team sees it

  @SC-207 @approved @UC-25-7a
  Scenario: The team wants a different plan
    Given a change, Guests pay by gift card, of the hub shop, and a plan that the team was shown
    When the product team says what is to be different in the plan
    Then the coding agent corrects the plan, checks it again, and shows it again
    And no code is written

  @SC-208 @approved @UC-25-8a
  Scenario: Specifications that contradict each other are corrected first
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, and two specifications that contradict each other
    When the coding agent checks the specifications together
    Then it corrects them, and starts the next round
    And no code is written before a round finds nothing

  @SC-209 @approved @UC-25-10a
  Scenario: Something is not decided during the work
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, which changes shop-api and shop-web
    When the coding agent finds that it has to know for shop-api whether a gift card pays a tip
    Then the question is in questions.md, and in the plan at the code of shop-api
    And the coding agent asks it, and goes on with shop-web
    And nothing is merged before it is answered

  @SC-210 @approved @UC-25-11a
  Scenario: A problem in the code is corrected
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, and code with a fault
    When the review of the code finds the fault
    Then the coding agent corrects it, and starts the next round with the tool checks
    And the code is committed only once a round finds nothing

  @SC-211 @approved @UC-25-11b
  Scenario: The rounds have reached their cap
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, whose code is in round 3 of 3
    When the review of the code finds a problem again
    Then the coding agent says what is still open, and asks how to go on

  @SC-212 @approved @UC-25-12a
  Scenario: A plan that implements no Scenario
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, which only renames a component
    When the coding agent has committed the code
    Then it goes on with the checks of the hub, and flags no Scenario

  @SC-213 @approved @UC-25-13a
  Scenario: A check of the hub fails
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, whose code is committed, and a check of the hub that fails
    When the coding agent runs the checks of the hub
    Then it corrects what fails, and runs them again
    And no pull request is opened before they pass

  @SC-214 @approved @UC-25-15a
  Scenario: A CI check fails
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, whose pull requests are open, and a CI check that fails
    When the coding agent reads the CI checks
    Then it corrects what fails, runs the checks of the hub again, and pushes it
    And it waits for the CI checks and the review again

  @SC-215 @approved @UC-25-15b
  Scenario: A review does not come in time
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, whose pull requests are open, and no review of them for 30 minutes
    When the time to wait is over
    Then the coding agent says what it waits for, and asks how to go on
    And nothing is merged

  @SC-216 @approved @UC-25-15c
  Scenario: A repository has no CI checks
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, and a rule of shop-api that says that it has no CI checks
    When the pull request of shop-api is opened
    Then the coding agent goes on without them, and waits for the review alone

  @SC-217 @approved @UC-25-16a
  Scenario: A person reviews before the merge
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, with an open review of an engineer before the merge
    When the coding agent comes to the review
    Then it says what is to be reviewed, and by whom, and merges nothing
    And it merges once the engineer accepts

  @SC-218 @approved @UC-25-16b
  Scenario: The reviewer does not accept
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, with an open review of an engineer before the merge
    When the engineer says what is to be different
    Then the coding agent corrects it, checks it again, and asks the engineer again
    And the review stays open until the engineer accepts

  @SC-219 @approved @UC-25-16c
  Scenario: The plan has a step of the team
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, with the step deploy-to-test after the merge of shop-api, by the skill shop-release
    When the pull request of shop-api is merged
    Then the coding agent deploys it as the skill says, and marks the step, before it goes on

  @SC-220 @approved @UC-25-16d
  Scenario: The default branch has changed
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, whose pull requests are open, and a conflict with the default branch of shop-api
    When the coding agent wants to merge the pull request of shop-api
    Then it brings the branch up to date, and resolves the conflict
    And it checks the code again before it merges

  @SC-221 @approved @UC-25-16e
  Scenario: The agent may not merge
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, and no right of the coding agent to merge in shop
    When the coding agent wants to merge the pull request of shop
    Then it says that it may not, and which pull requests are merged already
    And the branches and the worktrees are still there

  @SC-222 @approved @UC-25-17a
  Scenario: Work that is not merged is kept
    Given a change, Guests pay by gift card, of the hub shop, with a plan that the team has asked to implement, whose pull requests are merged, and a file in the worktree of shop-api that was never committed
    When the coding agent cleans up
    Then the worktree of shop-api is still there, and the coding agent says what is in it
    And the other worktrees are deleted
