# LogLine: Line of the log

A line of the log of uspecsui, which every window writes to the file of the day.

- status: approved
- type: Entity
- identity: its time and its process
- fields:
  - time: datetime, to the millisecond, in the local time of the machine
  - process: integer, the ID of the process of its window, which tells the lines of two windows apart
  - level: one of `Error`, `Warn`, `Info`, `Debug`
  - message: text(5242880), with the lines under it that have no time of their own, such as a backtrace; at most the 5 MB of a day
