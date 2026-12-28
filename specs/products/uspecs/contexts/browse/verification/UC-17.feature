Feature: Open a page on its remote

  @SC-35 @approved @implemented @UC-17-main @UC-17-R1
  Scenario: The file of an item, on the branch tracked, at the line of the item
    Given uspecsui is open on its own specification, in a checkout of untillpro/uspecs on GitHub whose branch tracks origin/main
    And the analyst opened the page of the rule Tab-BR-1, which is written inside the file of the element Tab
    When the analyst right-clicks the page, and chooses Open File on Remote under Open on Remote (Web)
    Then the browser shows contexts/browse/model/Tab.md of the branch main on GitHub, in its source, at the line of Tab-BR-1

  @SC-36 @approved @implemented @UC-17-1a
  Scenario: A folder, on a tag picked
    Given uspecsui is open on its own specification, in a checkout of untillpro/uspecs on GitHub that knows the tag v1
    When the analyst right-clicks the folder goals in the tree, chooses Open Folder on Remote From…, and picks v1 in the palette
    Then the browser shows the folder goals of the tag v1 on GitHub

  @SC-135 @approved @implemented @UC-17-1b @UC-17-R2
  Scenario: A repository and the code of a project, on their own remote
    Given the project kitchen-web of the specifications hub shop, whose root is .repos/kitchen/web/, and the repository kitchen, https://github.com/acme/kitchen, default branch main, not mounted
    When the analyst right-clicks kitchen in the tree, and chooses Open on Remote (Web)
    Then the browser shows https://github.com/acme/kitchen
    And the menu of kitchen-web has, under Open on Remote (Web), Open Specification on Remote, Open Specification on Remote From…, and Open Code on Remote, which shows https://github.com/acme/kitchen/tree/main/web
    And the menu of a file of the specification still has Open File on Remote, and Open File on Remote From…
