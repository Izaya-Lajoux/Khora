---
status: accepted
date: 2026-12-13
---

# Keep the roadmap, the backlog and the logbook as three project records

## Context and Problem Statement

Khôra grows increment by increment,
each playable from end to end,
and an increment meets its definition of done
when every criterion that it lists passes on one commit
([VERDICT-5](../reference/test-strategy/method.md)).
Three questions stay outside the code and the living documentation:
in which sequence the increments come,
which work comes next,
and what the work tried and measured, with which result, on which date.
The [writing style](../reference/writing-style.md) asks for a decision
that sets the directory and the template
of every new kind of project record.
Where does the repository keep these three answers,
and in which form?

## Decision Drivers

- A clone of the repository holds everything needed to work on it.
- One record answers one question.
- An entry about the past stays true of its date.
- One piece of work is active at a time.
- Each increment names the criteria of its definition of done.

## Considered Options

1. The tracker of the host, with a logbook in the repository
2. One planning page for the plan, the next work and the history
3. Three project records, with a logbook that grows as one page
4. Three project records, with one file per entry of the logbook

## Decision Outcome

Chosen option: "Three project records,
with one file per entry of the logbook",
because each record then answers one question,
a clone holds all three with the code that they describe,
and an entry of the logbook stays as its author wrote it,
while Git keeps the history of the two pages that change.

| Record | Place | Template |
| --- | --- | --- |
| Roadmap | `documentation/roadmap.md` | Milestones, then increments in their sequence; each increment states what a player can do, the criteria that it adds and the items of the backlog that it waits for |
| Backlog | `documentation/backlog.md` | One active item with its card, then the next items by rank, then the parked items with the condition of their return; each item is a task, an experiment or a question |
| Logbook | `documentation/logbook/YYYY-MM-DD-title.md`, listed by `documentation/logbook/README.md` | One file per entry, a measurement or a note, with its date, its question, its conditions, its result, its consequences and its evidence |

### Consequences

- Good, because a clone holds the files of the project
  and their history ([GitHub, backing up a repository][github-backup]),
  so the sequence, the next work and the measurements
  travel with the code that they describe.
- Good, because the backlog is one ranked list
  from which one item is active at a time,
  as a product backlog is the single ordered source of work
  ([Scrum Guide][scrum-guide])
  and an explicit limit on the work items in progress
  keeps unfinished work small ([Kanban Guide][kanban-guide]).
- Good, because an entry of the logbook carries its date,
  its subject and its protocol, and is never erased,
  as a laboratory notebook keeps its entries
  ([Schnell, 2015][schnell]).
- Good, because a measured entry states how a program produced its result,
  with its seeds and the raw data behind it
  ([Sandve and others, 2013][sandve]),
  as RECORD-1 and RECORD-2 ask of every result
  ([method](../reference/test-strategy/method.md)).
- Good, because the name of an entry starts with its date,
  so that sorting the names as strings sorts the entries in time
  ([RFC 3339, section 5.1][rfc-3339]).
- Bad, because the roadmap and the backlog change with the work,
  and only the history of Git keeps their earlier states
  ([Pro Git, viewing the commit history][git-log]).
- Bad, because the backlog has none of the boards, notifications
  and links from pull requests that the tracker of a host offers
  ([GitHub, about issues][github-issues]).

### Confirmation

CRITERION-ARCHITECTURE-28 inspects the three records:
every increment lists criteria that the test strategy defines,
the roadmap places every criterion,
at most one item of the backlog is active,
and every entry of the logbook keeps its date, its kind and its evidence,
unchanged since the commit that added it.

## Pros and Cons of the Options

### The tracker of the host, with a logbook in the repository

- Good, because issues plan, discuss and track work,
  with labels, the milestones of the host and links to pull requests
  ([GitHub, about issues][github-issues]).
- Bad, because the plan then lives beside the repository,
  while a clone holds the files of the project and their history
  ([GitHub, backing up a repository][github-backup]).

### One planning page for the plan, the next work and the history

- Good, because one page is the single source of the work to do,
  as a product backlog is ([Scrum Guide][scrum-guide]).
- Bad, because a page that answers three questions
  lets the kinds of writing bleed into each other
  ([Diátaxis, the map][diataxis-map]),
  and an entry about the past then shares a file
  with a plan that changes,
  while a laboratory notebook never erases an entry
  ([Schnell, 2015][schnell]).

### Three project records, with a logbook that grows as one page

- Good, because one page reads from the first entry to the last,
  with its table of contents at the top
  ([Schnell, 2015][schnell]).
- Bad, because every new entry then changes the same file,
  so the history of Git shows an added entry and a corrected one
  as the same kind of change to one file
  ([Pro Git, viewing the commit history][git-log]).

## More Information

Revisit if the backlog outgrows one page,
or if other people come to share the work:
the tracker of a host then pays for its boards and its notifications.

- [Diátaxis, the map][diataxis-map]
- [GitHub, about issues][github-issues]
- [GitHub, backing up a repository][github-backup]
- [Kanban Guide][kanban-guide]
- [Pro Git, viewing the commit history][git-log]
- [RFC 3339, date and time on the Internet][rfc-3339]
- [Sandve and others, 2013, ten simple rules
  for reproducible computational research][sandve]
- [Schnell, 2015, ten simple rules
  for a computational biologist's laboratory notebook][schnell]
- [Scrum Guide][scrum-guide]

[diataxis-map]: https://diataxis.fr/map/
[git-log]: https://git-scm.com/book/en/v2/Git-Basics-Viewing-the-Commit-History
[github-backup]: https://docs.github.com/en/repositories/archiving-a-github-repository/backing-up-a-repository
[github-issues]: https://docs.github.com/en/issues/tracking-your-work-with-issues/learning-about-issues/about-issues
[kanban-guide]: https://kanbanguides.org/english/
[rfc-3339]: https://www.rfc-editor.org/rfc/rfc3339#section-5.1
[sandve]: https://pmc.ncbi.nlm.nih.gov/articles/PMC3812051
[schnell]: https://pmc.ncbi.nlm.nih.gov/articles/PMC4565690
[scrum-guide]: https://www.scrumguides.org/scrum-guide.html
