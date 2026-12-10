Feature: Switch the product shown

  @SC-13 @approved @UC-7-main
  Scenario: The switch goes to the page last left in a product
    Given a hub of shop and kiosk, whose window last left kiosk on kiosk:UC-1, and no tab shows kiosk
    When the analyst picks kiosk in the switch of the heading Products
    Then the preview tab shows kiosk:UC-1, and the tree shows kiosk
