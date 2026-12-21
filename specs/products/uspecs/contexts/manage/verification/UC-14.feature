Feature: Check for updates

  @SC-28 @approved @UC-14-main
  Scenario: A newer uspecsui is out
    Given uspecsui 0.5.0, and npm has 0.6.0 as the latest
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that uspecsui 0.6.0 is out, and this is 0.5.0, with npm install -g uspecsui@latest to copy

  @SC-29 @approved @UC-14-2a
  Scenario: Npm cannot be reached
    Given the machine is offline
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that npm could not be reached, and why

  @SC-66 @approved @UC-14-2b
  Scenario: A newer alpha is out
    Given uspecsui 0.9.0-alpha, built from the commit 1111111, and the tag uspecsui-alpha on GitHub names the commit 2222222
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that a newer alpha is out, built from 2222222, and this one is built from 1111111, with Update and Restart, and a button that opens the release page

  @SC-67 @approved @UC-14-2b
  Scenario: This alpha is the newest
    Given uspecsui 0.9.0-alpha, built from the commit that the tag uspecsui-alpha on GitHub names
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that this alpha is the newest

  @SC-68 @approved @UC-14-2b1a
  Scenario: A local build
    Given uspecsui 0.9.0-alpha, built on the machine
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that this is a local build, of no alpha, and that there is nothing to check, and GitHub is not asked

  @SC-69 @approved @UC-14-2b1b
  Scenario: GitHub cannot be reached
    Given uspecsui 0.9.0-alpha, built from a commit, and the machine is offline
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that GitHub could not be reached, and why

  @SC-70 @approved @UC-14-2b1c
  Scenario: No alpha is published now
    Given uspecsui 0.9.0-alpha, built from a commit, and the workflow has deleted the release uspecsui-alpha, to make it again
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that no alpha of uspecsui is published now, and to check again later

  @SC-95 @approved @implemented @UC-14-2b2a @UC-14-R1
  Scenario: The analyst updates and restarts
    Given uspecsui 0.9.0-alpha on Windows, built from the commit 1111111 and installed in ~/.uspecsui/builds/aaaaaaaaaaaa, an older build in ~/.uspecsui/builds/bbbbbbbbbbbb that does not run, and the tag uspecsui-alpha names the commit 2222222, whose archive uspecsui-win32-x64.tar.gz matches its line in SHA256SUMS
    When the analyst clicks Update and Restart in the notification that a newer alpha is out
    Then the notification says how much of uspecsui-win32-x64.tar.gz is downloaded, and the steps after it
    And the archive is unpacked into ~/.uspecsui/builds, in a folder named by the first 12 digits of its SHA-256, and ~/.uspecsui/current points to it
    And ~/.uspecsui/builds/bbbbbbbbbbbb is removed, and the PATH is unchanged
    And uspecsui starts again from ~/.uspecsui/current, with the same folder, profile, and tabs, and the window that clicked closes

  @SC-96 @approved @implemented @UC-14-2b2a2a
  Scenario: The download of the alpha fails
    Given a newer alpha is out, and the release has no archive for the platform, so that GitHub answers 404
    When the analyst clicks Update and Restart
    Then the notification says that the alpha could not be downloaded, and that GitHub answered 404, with Try Again
    And ~/.uspecsui is unchanged, and the window keeps running

  @SC-97 @approved @implemented @UC-14-2b2a2b
  Scenario: The analyst cancels the update
    Given a newer alpha is out
    When the analyst clicks Update and Restart, then Cancel while the archive downloads
    Then the notification says that the update is cancelled, and offers the newer alpha again
    And ~/.uspecsui is unchanged

  @SC-98 @approved @implemented @UC-14-2b2a3a
  Scenario: The archive does not match SHA256SUMS
    Given a newer alpha is out, and its archive downloaded does not match its line in SHA256SUMS
    When the analyst clicks Update and Restart
    Then the notification says that the archive does not match SHA256SUMS, with both hashes, and Try Again
    And ~/.uspecsui is unchanged, and the window keeps running

  @SC-99 @approved @implemented @UC-14-2b2a2b
  Scenario: The update takes over 5 minutes
    Given a newer alpha is out, and its download stalls
    When the analyst clicks Update and Restart, and 5 minutes pass from the click
    Then the notification says that the update took over 5 minutes, and is stopped, and offers the newer alpha again
    And ~/.uspecsui is unchanged

  @SC-100 @approved @implemented @UC-14-2b2a4a
  Scenario: The alpha cannot be installed
    Given a newer alpha is out, and its archive matches SHA256SUMS, but ~/.uspecsui/builds cannot be written
    When the analyst clicks Update and Restart
    Then the notification says that the alpha could not be installed, and why, with Try Again, and the window keeps running

  @SC-101 @approved @implemented @UC-14-2b2a5a
  Scenario: The build installed does not start
    Given a newer alpha is out, and its archive holds no app/uspecsui.exe
    When the analyst clicks Update and Restart
    Then the notification says that the alpha is installed but did not start, and why, and the window keeps running

  @SC-102 @approved @implemented @UC-14-2b2a @UC-14-R1
  Scenario: A build already unpacked is used again
    Given a newer alpha is out, and ~/.uspecsui/builds holds the folder named by the hash of its archive already, which current does not point to
    When the analyst clicks Update and Restart
    Then the archive is not unpacked again, ~/.uspecsui/current points to that folder, and uspecsui starts again from it
