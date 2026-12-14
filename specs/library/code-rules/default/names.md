# Names

## Rules

### CR-1: The repository names no one who uses uspecs

No file and no commit message names a customer, or a product, a service, or a team of a company that uses uspecs; an example, a rule, or a message says it in the words of the industry, e.g. a shop, a kitchen, or a payment provider. A name committed by mistake is removed from the history before the commit is pushed.

- status: approved
- when: writing an example, a fixture, a message of the checker, or a commit message, where a name slips in
- violation: an example of the skill named after a product of a company that uses uspecs, or a commit message that names its task
- fix: the example renamed in the words of the industry, and the commit message reworded before the push
