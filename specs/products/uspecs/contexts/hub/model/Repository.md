# Repository

A repository that the software projects of the hub are in: one that `.specshub/repos.yml` lists, or that of the hub itself; what is known of it is what the hub says, so that it need not be mounted.

- status: approved
- type: Entity
- identity: its name, within its hub; the repository of the hub itself, when `repos.yml` does not list it, is known apart from a listed one of the same name, and is the same in every checkout, whatever its folder is called
- owner: [`Hub`]
- fields:
  - name: string(255), e.g. `kitchen`; that of the repository of the hub itself, when `repos.yml` does not list it, is the name of the hub, as the line of the hub in the tree shows it
  - url?: string(2000), its web page, e.g. `https://github.com/acme/kitchen`; none when the repository of the hub itself has no remote `origin`
  - default_branch?: string(255), e.g. `main`; none when Git does not know that of the repository of the hub itself
  - projects*: [`Project`], those whose root is in it, by their IDs, case aside

## Rules

### Repository-BR-1: The repository of a project is where its root is

A project is in one repository: that of `repos.yml` whose folder under `.repos/`, or under the folder that `repos:` of `hub.yml` names, its root is in, e.g. `kitchen` for `.repos/kitchen/web/`, and else that of the hub itself, which is one that `repos.yml` lists when their URLs name the same repository, over HTTPS or SSH.

- upstreams: [Maxim]
- status: approved

So the specification of a project says nothing new: its root tells its repository, mounted or not.

### Repository-BR-2: The repositories of a hub

The repositories of a hub are all those that `repos.yml` lists, those with no project too, and the repository of the hub itself when a project is in it.

- upstreams: [Maxim]
- status: approved

So whoever reads the hub sees which repositories have no project specified yet.

[`Hub`]: Hub.md
[`Project`]: Project.md
[Maxim]: ../../../origins/Maxim.md
