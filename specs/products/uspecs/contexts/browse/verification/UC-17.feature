Feature: Open a page on its remote

  @SC-35 @proposed @UC-17-main @UC-17-R1
  Scenario: The file of an item, on the branch tracked, at the line of the item
    Given uspecsui is open on its own specification, in a checkout of untillpro/uspecs on GitHub whose branch tracks origin/main
    And the analyst opened the page of the rule Tab-BR-1, which is written inside the file of the element Tab
    When the analyst right-clicks the page, and chooses Open File on Remote under Open on Remote (Web)
    Then the browser shows contexts/browse/model/Tab.md of the branch main on GitHub, in its source, at the line of Tab-BR-1

  @SC-36 @proposed @UC-17-1a
  Scenario: A folder, on a tag picked
    Given uspecsui is open on its own specification, in a checkout of untillpro/uspecs on GitHub that knows the tag v1
    When the analyst right-clicks the folder goals in the tree, chooses Open Folder on Remote From…, and picks v1 in the palette
    Then the browser shows the folder goals of the tag v1 on GitHub
