# Template

This page states how a component of Khôra receives a form,
which template node each form occupies,
and which dependencies each template node allows.
[ADR 0014](../../decisions/0014-structure-khora-as-a-modular-monolith-of-hexagonal-modules.md)
adopts this template,
and the architecture test of
[ADR 0018](../../decisions/0018-check-the-dependency-rules-with-an-architecture-test.md)
checks it.
The [glossary](../glossary.md) defines every term of this page.

## Forms

A decision list gives each component one form.
The list asks six questions in sequence,
and the first question that answers yes gives the form.
The last question always answers yes.

```text
κ(x) = f_min{i : q_i(x)}
F    = {adapter, configurator, technical library,
        shared kernel, policy, module}
```

| Question | Form | Template node | Source |
| --- | --- | --- | --- |
| q1 · Does the component change with a technology? | Adapter | `source/modules/<module>/driving-adapters/…`, `source/modules/<module>/driven-adapters/…` | [Cockburn, 2005][cockburn-2005]; [Cockburn, 2022][cockburn-2022] |
| q2 · Does it assemble modules for a delivery? | Configurator | `source/configurators/<configuration>/` | [Cockburn, 2025][cockburn-2025]; [Seemann, 2011][seemann] |
| q3 · Does it hold no domain rule, with an equivalent outside the repository? | Technical library | `source/technical-libraries/<library>/` | ADR 0014; [Evans, 2015][evans-2015], generic subdomains |
| q4 · Is it a small model that several modules share and change by agreement? | Shared kernel | `source/shared-kernel/` | [Evans, 2015][evans-2015] |
| q5 · Is it a variation of a rule inside another component? | Policy | Inside `source/modules/<module>/domain/`, or inside its `application/` when it calls a driven port | [Evans, 2015][evans-2015]; [Cockburn, 2022][cockburn-2022] |
| q6 · Otherwise, does it have its own reason to change, data and rules, orthogonal to the existing modules? | Module | `source/modules/<module>/` | [Parnas, 1972][parnas]; [Evans, 2015][evans-2015] |

A component that fails the orthogonality test at q6
joins the module from which it does not separate.
A joined component is not a form:
it becomes part of that module.

| Identifier | Rule | Basis |
| --- | --- | --- |
| FORM-1 | A reader who classifies a component MUST ask the six questions in sequence and MUST give it the form of the first question that answers yes. | [Rivest, 1987][rivest], decision lists |
| FORM-2 | In doubt, a component SHOULD join an existing module. | ADR 0014 |
| FORM-3 | Before code exists for a component, its record MUST state its definition, form, subdomain, template node, reason to change, the data it writes, what it reads, what it offers, what it requires, its invariants, its test of orthogonality, its open questions and what would refute its form. | ADR 0014 |

A policy and a driven port separate as follows.
If the realisation does the work, and the work is a domain rule,
the component is a policy inside the domain.
If the realisation translates and then calls an actor,
the component is a driven port with its driven adapters.
If a domain rule has a part done outside,
the rule stays in the domain,
and a policy of the application calls the driven port.

## Modules

Two components are orthogonal
when four conditions hold together.

| Condition | Statement | Check | Source |
| --- | --- | --- | --- |
| Distinct reasons to change | The two components change for different motives. | Their change coupling stays at or below the threshold. | [Parnas, 1972][parnas] |
| Disjoint writes | Neither writes the data of the other: O(X) ∩ O(Y) = ∅. | Each datum is private to the module that writes it. | [Bernstein, 1966][bernstein], third condition |
| Separate tests | Each one passes its tests with the other replaced by a test double. | The test suite of each runs without the other. | [Fowler, 2006][fowler-test-double] |
| Isolated internal changes | A change inside one never touches the other. | No dependency reaches the inside of another module. | [Parnas, 1972][parnas] |

Change coupling refutes orthogonality with facts.
V(X) is the set of commits that change X.

```text
c(X, Y) = |V(X) ∩ V(Y)| / |V(X) ∪ V(Y)|
s       = 0.3
window  = the latest 50 commits that change X or Y
```

Without a history,
a forecast applies the same formula
to a list of expected changes.
[Code Maat][code-maat] reports change coupling
from the history of a repository,
with a default minimum of 30 percent.

| Identifier | Rule | Basis |
| --- | --- | --- |
| MODULE-1 | To become a module, a component MUST be orthogonal to every existing module. | [Parnas, 1972][parnas]; ADR 0014 |
| MODULE-2 | When the change coupling of two modules exceeds s, the two modules MUST merge, or their boundary MUST move until it falls to s or below. | ADR 0014 |

The subdomain of a component says how much care it receives,
not which form it takes.

| Subdomain | Meaning | Care |
| --- | --- | --- |
| Core domain | What distinguishes Khôra and exists nowhere else. | A module, with written invariants and a complete test suite. |
| Supporting subdomain | What serves the core domain without distinguishing it. | A lighter module, or a policy of a module of the core domain. |
| Generic subdomain | A model whose equivalent exists outside the repository. | A technical library or an external package. |
| No subdomain: infrastructure | Execution, persistence, technology. | A technical library or an adapter. |

[Evans, 2015][evans-2015] names the core domain
and the generic subdomains, and keeps the core domain small.

## Tree

The template names no concept of the domain.
Fixed names and parameters in angle brackets make the tree.

```text
<repository>/
  source/
    modules/
      <module>/
        domain/
        application/
          tests/
            for-<driving-purpose>/
        driving-ports/
          for-<driving-purpose>/
        driven-ports/
          for-<driven-purpose>/
        driving-adapters/
          for-<driving-purpose>/
            <technology>/
        driven-adapters/
          for-<driven-purpose>/
            test-double/
            <technology>/
            <other-module>/
    shared-kernel/
    technical-libraries/
      <library>/
    configurators/
      <configuration>/
```

The domain holds the rules and the state of its module.
The application realises the driving ports of its module
and coordinates its domain and its driven ports,
as the application layer does above the domain layer
([Evans, 2015][evans-2015], layered architecture).

| Parameter | Meaning | Form of the name |
| --- | --- | --- |
| `<repository>` | The repository | `khora` |
| `<module>` | A module that the decision list keeps | Full English words |
| `<other-module>` | The module that a connector calls | The name of another `<module>` |
| `<driving-purpose>`, `<driven-purpose>` | The purpose of a port | `<gerund>-<object>` |
| `<gerund>` | An English verb in *-ing* | One word |
| `<object>` | What the verb acts on | Full English words |
| `<technology>` | What an adapter translates | Its name, in full words |
| `<library>` | What a technical library computes | Full English words |
| `<configuration>` | A named assembly of adapters | Its use, in full words |

A name has no limit of length, in words or in characters.
The rank of a package orders the dependencies:
0 for the shared kernel and the technical libraries,
1 for domains and ports, 2 for adapters, 3 for applications
and 4 for configurators.

## Dependencies

x → y means that the manifest of x declares y.
L_x is the closed list of the external packages
that x may depend on.
A rule says nothing about test dependencies
unless it names them.

| Identifier | Rule | Basis |
| --- | --- | --- |
| EXTERNAL-PACKAGE-1 | A package MUST NOT depend on an external package that its closed list omits, and the closed list of a port MUST be empty. | ADR 0014 |
| EXTERNAL-PACKAGE-2 | Each package MUST declare its closed list in its own manifest, under the key `allowed-external-packages` of the table `package.metadata.architecture`. | [ADR 0019](../../decisions/0019-declare-the-allowed-external-packages-in-each-manifest.md); [Cargo, the metadata table][cargo-manifest] |
| DEPENDENCY-1 | A port MAY depend on the shared kernel, and MUST NOT depend on any other package of the repository. | [Cockburn, 2025][cockburn-2025]: the application owns its interfaces |
| DEPENDENCY-2 | An application MAY depend on the domain and the ports of its module, on the shared kernel and on technical libraries, and MUST NOT depend on any other package of the repository. In tests, it MAY also depend on the test doubles of its module. | [Garrido de Paz, 2018][garrido-de-paz] |
| DEPENDENCY-3 | An adapter MUST depend on its port, MAY depend on the shared kernel, and MUST NOT depend on any other package of the repository, except as DEPENDENCY-4 allows. | [Garrido de Paz, 2018][garrido-de-paz] |
| DEPENDENCY-4 | A driven adapter MAY also depend on one driving port of one other module; it is then a connector, and its closed list MUST be empty. | [Evans, 2015][evans-2015], anticorruption layer |
| DEPENDENCY-5 | A package MUST NOT depend on a configurator, in tests included. | [Seemann, 2011][seemann] |
| DEPENDENCY-6 | The shared kernel MUST NOT depend on any package, of the repository or external, and MUST hold types only. | [Evans, 2015][evans-2015]; ADR 0014 |
| DEPENDENCY-7 | A technical library MAY depend on other technical libraries, without a cycle, and MUST NOT depend on any other package of the repository. | [Martin, 1996][martin-1996] |
| DEPENDENCY-8 | A test dependency MUST go to a package of strictly lower rank; between technical libraries, it MUST NOT close a cycle; DEPENDENCY-2 and DEPENDENCY-5 still apply. | [ADR 0020](../../decisions/0020-allow-a-test-dependency-only-towards-a-lower-rank.md) |
| DEPENDENCY-9 | A domain MAY depend on the shared kernel and on technical libraries, and MUST NOT depend on any other package of the repository. | [Evans, 2015][evans-2015], layered architecture; Cargo refuses a cycle that no test dependency breaks ([guppy, cycles][guppy-cycles]) |
| REALISATION-1 | An application MUST realise each of its driving ports, a driven adapter MUST realise its driven port, and a driving adapter MUST call its driving port. | [Garrido de Paz, 2018][garrido-de-paz] |
| PORT-1 | Each driving port MUST have a test harness and at least one driving adapter or connector that calls it, and each driven port MUST have a test double and at least one other driven adapter. | [Garrido de Paz, 2018][garrido-de-paz] |
| TEMPLATE-NODE-1 | Every package of the repository MUST occupy one template node and MUST carry the name that its path gives. | [Kladov, 2021][kladov] |
| CONNECTOR-1 | The graph in which a module points at every module that one of its connectors calls SHOULD stay without a cycle. | ADR 0014 |

The rules have four consequences, which follow by demonstration.

1. Outside tests, only a configurator depends on an application
   or on an adapter.
2. Every allowed dependency goes down one rank or more,
   except between technical libraries,
   where DEPENDENCY-7 and DEPENDENCY-8 forbid a cycle:
   the graph of dependencies has no cycle,
   test dependencies included.
3. Without a shared kernel, a technical library or a policy,
   the template reduces to Ports & Adapters
   with a connector between modules.
4. With one package per module,
   the graph of packages has no cycle
   exactly when the graph of connectors has none.

## Names

| Identifier | Rule | Basis |
| --- | --- | --- |
| NAME-1 | A port MUST carry a name of the form `for-<gerund>-<object>`, and that name MUST stay true when the technology of its adapters changes. | [Cockburn, 2025][cockburn-2025]; [Garrido de Paz, 2018][garrido-de-paz] |
| NAME-2 | A configuration MUST take its name from its use, never from a device or a technology. | ADR 0014 |
| NAME-3 | A parameter MUST NOT repeat a fixed name of the tree, and a `<technology>` MUST NOT repeat the name of a module. | ADR 0014 |

The name of a package joins the segments of its path
with hyphens, leaves out `<repository>/source/modules/`
for a module and `<repository>/source/` for the rest,
and puts each family name in the singular:
`driving-ports` becomes `driving-port`,
`technical-libraries` becomes `technical-library`.
[Kladov, 2021][kladov] keeps the name of each directory
equal to the name of its package.
Cargo passes the name of a package to the compiler
with each hyphen replaced by an underscore
([Rust RFC 940][rfc-940]),
so the language module of a template node
writes `driving-ports` as `driving_ports`.

## Checks and judgements

| Rules | Means | Judgement that remains |
| --- | --- | --- |
| EXTERNAL-PACKAGE-1, EXTERNAL-PACKAGE-2 | The external packages of each package, compared with its closed list | Whether an external package that speaks to an actor belongs in the list of an application rather than of an adapter |
| DEPENDENCY-1 to DEPENDENCY-7, DEPENDENCY-9 | The edges of the graph that [`cargo metadata`][cargo-metadata] reports, classed by family | Whether the shared kernel holds types only |
| DEPENDENCY-8 | The test dependencies of the same graph, classed by rank | — |
| REALISATION-1 | The compiler | — |
| PORT-1 | The tree | — |
| TEMPLATE-NODE-1, NAME-1, NAME-3 | The paths and the names | Whether the purpose of a port stays true when its technology changes |
| MODULE-1, MODULE-2 | The history of commits, or a forecast | Whether two reasons to change are distinct |

## References

- [Bernstein, 1966, Analysis of programs
  for parallel processing][bernstein]
- [Cargo, the manifest format][cargo-manifest]
- [Cargo, `cargo metadata`][cargo-metadata]
- [Cockburn, 2005, Hexagonal architecture][cockburn-2005]
- [Cockburn, 2022,
  Component-plus-Strategy generalizes Ports-and-Adapters][cockburn-2022]
- [Cockburn, 2025,
  Hexagonal Architecture (Ports & Adapters)][cockburn-2025]
- [Code Maat][code-maat]
- [Evans, 2015, Domain-Driven Design Reference][evans-2015]
- [Fowler, 2006, Test Double][fowler-test-double]
- [Garrido de Paz, 2018, Ports and Adapters Pattern][garrido-de-paz]
- [guppy, cycles in Cargo graphs][guppy-cycles]
- [Kladov, 2021, Large Rust Workspaces][kladov]
- [Martin, 1996, Granularity][martin-1996]
- [Parnas, 1972, On the criteria to be used
  in decomposing systems into modules][parnas]
- [Rivest, 1987, Learning decision lists][rivest]
- [Rust RFC 940, Hyphens considered harmful][rfc-940]
- [Seemann, 2011, Composition Root][seemann]

[bernstein]: https://www.scilit.net/publications/12b7d943e084581031adf9eb6fe3a55d
[cargo-manifest]: https://doc.rust-lang.org/cargo/reference/manifest.html
[cargo-metadata]: https://doc.rust-lang.org/cargo/commands/cargo-metadata.html
[cockburn-2005]: https://gist.github.com/timabell/4f6b6d222b7742f4784b3b306a0cfd43
[cockburn-2022]: https://alistaircockburn.com/Component%20plus%20strategy.pdf
[cockburn-2025]: https://alistaircockburn.com/Talk%202025-11%20Hexagonal.pdf
[code-maat]: https://github.com/adamtornhill/code-maat
[evans-2015]: https://domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf
[fowler-test-double]: https://martinfowler.com/bliki/TestDouble.html
[garrido-de-paz]: https://jmgarridopaz.github.io/content/hexagonalarchitecture
[guppy-cycles]: https://docs.rs/crate/guppy/0.15.2/source/src/graph/feature/cycles.rs
[kladov]: https://matklad.github.io/2021/08/22/large-rust-workspaces.html
[martin-1996]: https://staff.cs.utu.fi/~jounsmed/doos_06/material/Granularity.pdf
[parnas]: https://www.cse.sc.edu/~mgv/csce590f20/ParnasCriteria.pdf
[rfc-940]: https://rust-lang.github.io/rfcs/0940-hyphens-considered-harmful.html
[rivest]: https://people.csail.mit.edu/rivest/pubs/Riv87b.pdf
[seemann]: https://blog.ploeh.dk/2011/07/28/CompositionRoot/
