Feature: Discuss a change

  @SC-153 @approved @UC-24-R1
  Scenario: A change with no plan is checked
    Given the change shop-142-gift-cards, whose hubs are shop and bank, with _change.md, questions.md, and ideas.md written as the format says, and no plan
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports 0 errors, and exits with 0
    And no file of the folder has changed

  @SC-154 @approved @UC-24-R1
  Scenario: A question with no alternative is found
    Given the change shop-142-gift-cards, whose hubs are shop and bank, whose question 2 in questions.md has a solution and no alternative
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports an error at the line of question 2 in questions.md, which says that it has no alternative, and exits with 1

  @SC-155 @approved @UC-24-R1
  Scenario Outline: What is wrong in a document is found
    Given the change shop-142-gift-cards, whose hubs are shop and bank, where <what is wrong>
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports one error, in <file>, and exits with 1

    Examples:
      | what is wrong                                                | file         |
      | _change.md has no Outcome                                    | _change.md   |
      | _change.md names no hub                                      | _change.md   |
      | artifacts/rsch-gift-card-providers.md is not linked          | _change.md   |
      | a link under Contents leads to no file                       | _change.md   |
      | a follow-up is marked, and does not say what it was closed as | _change.md   |
      | two questions have the number 2                              | questions.md |
      | the solution of question 2 has no cost                       | questions.md |
      | an open idea says what it was closed as                      | ideas.md     |

  @SC-156 @approved @UC-24-R1
  Scenario: A section that the team has added is left alone
    Given the change shop-142-gift-cards, whose hubs are shop and bank, whose _change.md has a section Budget that the team has added
    When the coding agent runs uspecs.py change check on its folder
    Then the command reports 0 errors

  @SC-157 @approved @UC-24-R2
  Scenario: Two hubs of one name are told apart by their repositories
    Given a change whose hubs are shop-shop, the hub shop of example/shop, and shop-archive-shop, the hub shop of example/shop-archive, each with a worktree linked in .repos/
    And a plan of the hub shop-shop, with a Scenario that only this hub has
    When the coding agent runs uspecs.py change check on its folder
    Then the command looks for the Scenario in the worktree of example/shop, and reports 0 errors

  @SC-158 @approved @UC-24-R2
  Scenario: A hub with no worktree on this computer is named
    Given the change shop-142-gift-cards, whose hubs are shop and bank, with no link to shop in .repos/, a plan of the hub shop, and a checkout of the default branch of shop on the computer
    When the coding agent runs uspecs.py change check on its folder
    Then the command says that shop has no worktree of the change, and how to make one, and exits with 1
    And it reads nothing of the checkout of the default branch

  @SC-187 @approved @manual @UC-24-main
  Scenario: A change is discussed
    Given a change, Guests pay by gift card, of the hub shop
    When the product team says that a gift card can be used more than once, and decides the questions that the coding agent asks
    Then each question was in questions.md before it was asked, and has its answer now
    And the specification of shop says that what is left stays on the card, with no error
    And what the team has agreed to is staged, and nothing is committed

  @SC-188 @approved @UC-24-1a
  Scenario: A question is decided again
    Given a change, Guests pay by gift card, of the hub shop, whose question 2 is answered, no, only the bill, as the specification says too
    When the product team asks to decide question 2 again
    Then question 2 is open again
    And the coding agent shows what was written by the old answer, and asks it again

  @SC-189 @approved @UC-24-1b
  Scenario: Ideas are closed as the team decides
    Given a change, Guests pay by gift card, of the hub shop, with two open ideas
    When the coding agent proposes what becomes of each, and the product team decides
    Then each idea is closed, and says as what
    And the words of the team are as they were

  @SC-190 @approved @UC-24-1c
  Scenario: Something is made for the team
    Given a change, Guests pay by gift card, of the hub shop
    When the product team asks for a comparison of the providers of gift cards
    Then the comparison is in artifacts/, linked from _change.md

  @SC-191 @approved @UC-24-1d
  Scenario: A change is no longer wanted
    Given a change, Guests pay by gift card, of the hub shop, with work that is not committed
    When the product team says that it no longer wants the change
    Then the coding agent says what is not committed, and asks what to keep
    And nothing is removed before the team says so

  @SC-192 @approved @UC-24-2a
  Scenario: Another hub is found
    Given a change, Guests pay by gift card, of the hub shop
    When the coding agent finds that the change touches the hub bank too
    Then bank is among the hubs in _change.md
    And bank has a branch and a worktree, named by the ID of the change

  @SC-193 @approved @UC-24-2b
  Scenario: A repository is only read
    Given a change, Guests pay by gift card, of the hub shop
    When the coding agent has to read the repository shop-web, which the change does not alter
    Then shop-web is mounted on its default branch, and has no branch of the change

  @SC-194 @approved @UC-24-3a
  Scenario: Nothing is open
    Given a change, Guests pay by gift card, of the hub shop, where everything is decided
    When the product team asks what is still open
    Then the coding agent says that it has no question, and makes none up

  @SC-195 @approved @UC-24-5a
  Scenario: A question is not decided yet
    Given a change, Guests pay by gift card, of the hub shop, with the open question 2
    When the product team does not want to decide question 2 yet
    Then question 2 stays open
    And the coding agent goes on with what does not depend on it

  @SC-196 @approved @UC-24-8a
  Scenario: An error is corrected
    Given a change, Guests pay by gift card, of the hub shop, and an error that the checker finds in the specification
    When the coding agent runs the checks
    Then it corrects the specification, and runs them again until they find no error

  @SC-197 @approved @UC-24-10a
  Scenario: The team does not agree
    Given a change, Guests pay by gift card, of the hub shop, and a new text in the specification, not staged
    When the product team says what is to be different
    Then the coding agent corrects the text, and shows it again
    And it is not staged before the team agrees

  @SC-198 @approved @UC-24-11a
  Scenario: What is staged is committed, and not pushed
    Given a change, Guests pay by gift card, of the hub shop, with texts that are staged, and one that is not
    When the product team asks to commit
    Then what is staged is committed, and the other text is not
    And nothing is pushed
