# Manage

The Manage menu of the gear, at the foot of the activity bar, where the analyst changes the look of the window, opens the log or its folder, and checks for updates.

- upstreams:
  - [USPECSUI]
    - part: src/app.rs
- status: approved
- supports: [UC-12-1a1], [UC-13-1], [UC-13-2], [UC-14-1], [UC-14-2], [UC-14-3], [UC-14-2a1], [UC-14-2b1], [UC-14-2b2], [UC-14-2b1a1], [UC-14-2b1b1], [UC-14-2b1c1]
- leads_to: [`Window/Panel`]

## Drawing

### Themes

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" rows="0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop" active="shop" crumbs="shop"></win-editor-tabs>
  <win-item-header kind="PRD" large kind-name="Product" version="0.14" file="C:\work\shop\products\shop" name="shop" description="An online shop of a restaurant: guests order from the menu of a location, and pay by card."></win-item-header>
  <win-manage-menu open="Themes" look="Warm" appearance="System" icons="Muted"></win-manage-menu>
</win-frame>
```

### An update is out

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" rows="0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop" active="shop" crumbs="shop"></win-editor-tabs>
  <win-item-header kind="PRD" large kind-name="Product" version="0.14" file="C:\work\shop\products\shop" name="shop" description="An online shop of a restaurant: guests order from the menu of a location, and pay by card."></win-item-header>
  <win-notification message="uspecsui 0.8.0 is out, and this is 0.7.0." command="npm install -g uspecsui@latest"></win-notification>
</win-frame>
```

### An alpha is out

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" rows="0 | > | Origins | | 2; 0 | > | Goals and non-goals | | 2; 0 | > | Actors | | 3; 0 | > | Contexts | | 24; 0 | > | Design | | 6; 0 | GL | Glossary | | 8"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop" active="shop" crumbs="shop"></win-editor-tabs>
  <win-item-header kind="PRD" large kind-name="Product" version="0.14" file="C:\work\shop\products\shop" name="shop" description="An online shop of a restaurant: guests order from the menu of a location, and pay by card."></win-item-header>
  <win-notification message="A newer alpha of uspecsui is out, built from 2222222; this one is built from 1111111." command="curl -fsSL https://github.com/untillpro/uspecs/releases/download/uspecsui-alpha/install.sh | sh"></win-notification>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty
- [`Window/SpecTree`]: the tree of the product, at its first level
- [`Window/EditorTabs`]: the tab of the page open
- [`Window/ItemHeader`]: the head of the page open
- [`Window/ManageMenu`]: Output, Open Log Folder, the look, the appearance, and the folder icons under Themes, and Check for Updates: each choice applied at once and kept, [UC-12-1a1], [UC-13-1], [UC-13-2], [UC-14-1], [UC-14-2], [UC-14-2b1]; shows [`Settings`].(look, appearance, folder_icons)
- [`Window/Notification`]: says whether a newer uspecsui is out: this version is the latest, or a newer one is out, with the command that updates it to copy, or npm could not be reached; for an alpha build, this is the newest alpha, or a newer alpha is out, with the command that installs it to copy, or a local build has nothing to check, or GitHub could not be reached, or has no alpha now, [UC-14-3], [UC-14-2a1], [UC-14-2b2], [UC-14-2b1a1], [UC-14-2b1b1], [UC-14-2b1c1]

[USPECSUI]: ../../../../origins/USPECSUI.md
[UC-12-1a1]: ../../../../contexts/panel/uc/UC-12.md
[UC-13-1]: ../../../../contexts/manage/uc/UC-13.md
[UC-13-2]: ../../../../contexts/manage/uc/UC-13.md
[UC-14-1]: ../../../../contexts/manage/uc/UC-14.md
[UC-14-2]: ../../../../contexts/manage/uc/UC-14.md
[UC-14-3]: ../../../../contexts/manage/uc/UC-14.md
[UC-14-2a1]: ../../../../contexts/manage/uc/UC-14.md
[UC-14-2b1]: ../../../../contexts/manage/uc/UC-14.md
[UC-14-2b2]: ../../../../contexts/manage/uc/UC-14.md
[UC-14-2b1a1]: ../../../../contexts/manage/uc/UC-14.md
[UC-14-2b1b1]: ../../../../contexts/manage/uc/UC-14.md
[UC-14-2b1c1]: ../../../../contexts/manage/uc/UC-14.md
[`Window/Panel`]: Panel.md
[`Settings`]: ../../../../contexts/manage/model/Settings.md
