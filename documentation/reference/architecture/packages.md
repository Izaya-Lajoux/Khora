# Packages

This page gives the tree of Khôra,
the packages that it holds, the dependencies that each one may declare
and the adapter that each configuration connects to each port.
The [template](template.md) states the rules,
and the [modules](modules.md) page gives the reasons for each module.

## Tree

```text
khora/
  source/
    modules/
      simulation/
        domain/
        application/
          tests/
            for-evolving-universes/
            for-inspecting-universes/
        driving-ports/
          for-evolving-universes/
          for-inspecting-universes/
        driven-ports/
          for-evaluating-accelerations/
        driven-adapters/
          for-evaluating-accelerations/
            test-double/
            vulkan/
      role/
        domain/
        application/
          tests/
            for-running-sessions/
            for-managing-sessions/
            for-issuing-orders/
            for-observing-universes/
        driving-ports/
          for-running-sessions/
          for-managing-sessions/
          for-issuing-orders/
          for-observing-universes/
        driven-ports/
          for-advancing-universes/
          for-reading-universes/
          for-storing-saves/
        driving-adapters/
          for-running-sessions/
            monotonic-clock/
        driven-adapters/
          for-advancing-universes/
            test-double/
            simulation/
          for-reading-universes/
            test-double/
            simulation/
          for-storing-saves/
            test-double/
            file-system/
      presentation/
        domain/
        application/
          tests/
            for-playing-sessions/
        driving-ports/
          for-playing-sessions/
        driven-ports/
          for-observing-universes/
          for-issuing-orders/
          for-managing-sessions/
        driving-adapters/
          for-playing-sessions/
            vulkan/
            standard-streams/
        driven-adapters/
          for-observing-universes/
            test-double/
            role/
          for-issuing-orders/
            test-double/
            role/
          for-managing-sessions/
            test-double/
            role/
      toolchain/
        domain/
        application/
          tests/
            for-operating-repository/
        driving-ports/
          for-operating-repository/
        driven-ports/
          for-executing-jobs/
          for-inspecting-changes/
          for-reporting-progress/
          for-reading-workspaces/
        driving-adapters/
          for-operating-repository/
            command-line/
        driven-adapters/
          for-executing-jobs/
            test-double/
            development-shell/
          for-inspecting-changes/
            test-double/
            git/
          for-reporting-progress/
            test-double/
            terminal/
          for-reading-workspaces/
            test-double/
            cargo/
    shared-kernel/
    configurators/
      interactive/
      batch/
      development/
```

A template node becomes a package when its first user arrives:
PORT-1 forbids a port without a real caller or a real realisation.
The tree has no technical library yet,
and its family directory appears with the first one.

| Parameter | Values |
| --- | --- |
| `<repository>` | `khora` |
| `<module>` | `simulation`, `role`, `presentation`, `toolchain` |
| `<driving-purpose>` | `evolving-universes`, `inspecting-universes`, `running-sessions`, `managing-sessions`, `issuing-orders`, `observing-universes`, `playing-sessions`, `operating-repository` |
| `<driven-purpose>` | `evaluating-accelerations`, `advancing-universes`, `reading-universes`, `storing-saves`, `observing-universes`, `issuing-orders`, `managing-sessions`, `executing-jobs`, `inspecting-changes`, `reporting-progress`, `reading-workspaces` |
| `<technology>` | `vulkan`, `standard-streams`, `monotonic-clock`, `file-system`, `command-line`, `development-shell`, `git`, `terminal`, `cargo` |
| `<other-module>` | `simulation`, in the two connectors of `role`; `role`, in the three connectors of `presentation` |
| `<configuration>` | `interactive`, `batch`, `development` |

## Package table

The tree holds 57 packages.
Each module holds n packages:

```text
n = 2 + |P⁺| + |P⁻| + Σ_{p∈P⁺} t(p) + Σ_{p∈P⁻} (t(p) + 1)
```

where P⁺ and P⁻ are its driving and driven ports,
t(p) counts the adapters and connectors of port p inside the module,
test double aside,
the 2 counts the domain and the application,
and the + 1 counts the test double of each driven port:
7 for `simulation`, 16 for `role`, 14 for `presentation`
and 16 for `toolchain`.
The shared kernel and the three configurators make the other four.

| Package | Depends on, in the repository | Closed list |
| --- | --- | --- |
| `shared-kernel` | nothing | empty |
| `simulation-domain` | `shared-kernel` | `ode_solvers` |
| `simulation-application` | its domain, its 3 ports, `shared-kernel`; in tests, its test double | empty |
| `simulation-driving-port-for-evolving-universes` | `shared-kernel` | empty |
| `simulation-driving-port-for-inspecting-universes` | `shared-kernel` | empty |
| `simulation-driven-port-for-evaluating-accelerations` | `shared-kernel` | empty |
| `simulation-driven-adapter-for-evaluating-accelerations-test-double` | its port, `shared-kernel` | empty |
| `simulation-driven-adapter-for-evaluating-accelerations-vulkan` | its port, `shared-kernel` | `ash` |
| `role-domain` | `shared-kernel` | empty |
| `role-application` | its domain, its 7 ports, `shared-kernel`; in tests, its 3 test doubles | empty |
| `role-driving-port-for-issuing-orders` | `shared-kernel` | empty |
| `role-driving-port-for-managing-sessions` | `shared-kernel` | empty |
| `role-driving-port-for-observing-universes` | `shared-kernel` | empty |
| `role-driving-port-for-running-sessions` | `shared-kernel` | empty |
| `role-driven-port-for-advancing-universes` | `shared-kernel` | empty |
| `role-driven-port-for-reading-universes` | `shared-kernel` | empty |
| `role-driven-port-for-storing-saves` | `shared-kernel` | empty |
| `role-driving-adapter-for-running-sessions-monotonic-clock` | its port, `shared-kernel` | empty |
| `role-driven-adapter-for-advancing-universes-simulation` | its port, `shared-kernel`, `simulation-driving-port-for-evolving-universes` | empty |
| `role-driven-adapter-for-advancing-universes-test-double` | its port, `shared-kernel` | empty |
| `role-driven-adapter-for-reading-universes-simulation` | its port, `shared-kernel`, `simulation-driving-port-for-inspecting-universes` | empty |
| `role-driven-adapter-for-reading-universes-test-double` | its port, `shared-kernel` | empty |
| `role-driven-adapter-for-storing-saves-file-system` | its port, `shared-kernel` | empty |
| `role-driven-adapter-for-storing-saves-test-double` | its port, `shared-kernel` | empty |
| `presentation-domain` | `shared-kernel` | empty |
| `presentation-application` | its domain, its 4 ports, `shared-kernel`; in tests, its 3 test doubles | empty |
| `presentation-driving-port-for-playing-sessions` | `shared-kernel` | empty |
| `presentation-driven-port-for-issuing-orders` | `shared-kernel` | empty |
| `presentation-driven-port-for-managing-sessions` | `shared-kernel` | empty |
| `presentation-driven-port-for-observing-universes` | `shared-kernel` | empty |
| `presentation-driving-adapter-for-playing-sessions-standard-streams` | its port, `shared-kernel` | empty |
| `presentation-driving-adapter-for-playing-sessions-vulkan` | its port, `shared-kernel` | `ash`, `winit` |
| `presentation-driven-adapter-for-issuing-orders-role` | its port, `shared-kernel`, `role-driving-port-for-issuing-orders` | empty |
| `presentation-driven-adapter-for-issuing-orders-test-double` | its port, `shared-kernel` | empty |
| `presentation-driven-adapter-for-managing-sessions-role` | its port, `shared-kernel`, `role-driving-port-for-managing-sessions` | empty |
| `presentation-driven-adapter-for-managing-sessions-test-double` | its port, `shared-kernel` | empty |
| `presentation-driven-adapter-for-observing-universes-role` | its port, `shared-kernel`, `role-driving-port-for-observing-universes` | empty |
| `presentation-driven-adapter-for-observing-universes-test-double` | its port, `shared-kernel` | empty |
| `toolchain-domain` | nothing | empty |
| `toolchain-application` | its domain, its 5 ports; in tests, its 4 test doubles | empty |
| `toolchain-driving-port-for-operating-repository` | nothing | empty |
| `toolchain-driven-port-for-executing-jobs` | nothing | empty |
| `toolchain-driven-port-for-inspecting-changes` | nothing | empty |
| `toolchain-driven-port-for-reading-workspaces` | nothing | empty |
| `toolchain-driven-port-for-reporting-progress` | nothing | empty |
| `toolchain-driving-adapter-for-operating-repository-command-line` | its port | `clap` |
| `toolchain-driven-adapter-for-executing-jobs-development-shell` | its port | `serde_json` |
| `toolchain-driven-adapter-for-executing-jobs-test-double` | its port | empty |
| `toolchain-driven-adapter-for-inspecting-changes-git` | its port | empty |
| `toolchain-driven-adapter-for-inspecting-changes-test-double` | its port | empty |
| `toolchain-driven-adapter-for-reading-workspaces-cargo` | its port | `serde_json` |
| `toolchain-driven-adapter-for-reading-workspaces-test-double` | its port | empty |
| `toolchain-driven-adapter-for-reporting-progress-terminal` | its port | empty |
| `toolchain-driven-adapter-for-reporting-progress-test-double` | its port | empty |
| `configurator-development` | the 12 packages that it connects | empty |
| `configurator-interactive` | the 30 packages that it connects | `ash` |
| `configurator-batch` | the 29 packages that it connects | empty |

## Configurations

| Port | `interactive` | `batch` | `development` | Tests |
| --- | --- | --- | --- | --- |
| `simulation`, `for-evolving-universes` | Connector of `role` | Connector of `role` | — | Harness |
| `simulation`, `for-inspecting-universes` | Connector of `role` | Connector of `role` | — | Harness |
| `simulation`, `for-evaluating-accelerations` | `vulkan` | Not connected: processor realisations only | — | `test-double` |
| `role`, `for-running-sessions` | `monotonic-clock` | `monotonic-clock` | — | Harness |
| `role`, `for-managing-sessions` | Connector of `presentation` | Connector of `presentation` | — | Harness |
| `role`, `for-issuing-orders` | Connector of `presentation` | Connector of `presentation` | — | Harness |
| `role`, `for-observing-universes` | Connector of `presentation` | Connector of `presentation` | — | Harness |
| `role`, `for-advancing-universes` | `simulation` | `simulation` | — | `test-double` |
| `role`, `for-reading-universes` | `simulation` | `simulation` | — | `test-double` |
| `role`, `for-storing-saves` | `file-system` | `file-system` | — | `test-double` |
| `presentation`, `for-playing-sessions` | `vulkan` | `standard-streams` | — | Harness |
| `presentation`, `for-observing-universes` | `role` | `role` | — | `test-double` |
| `presentation`, `for-issuing-orders` | `role` | `role` | — | `test-double` |
| `presentation`, `for-managing-sessions` | `role` | `role` | — | `test-double` |
| `toolchain`, `for-operating-repository` | — | — | `command-line` | Harness |
| `toolchain`, `for-executing-jobs` | — | — | `development-shell` | `test-double` |
| `toolchain`, `for-inspecting-changes` | — | — | `git` | `test-double` |
| `toolchain`, `for-reporting-progress` | — | — | `terminal` | `test-double` |
| `toolchain`, `for-reading-workspaces` | — | — | `cargo` | `test-double` |

Once the driven adapter `vulkan` of `simulation` exists,
the configurator `interactive` creates one Vulkan device
and hands it to both `vulkan` adapters,
so that drawing and computation share the graphics card.
Until then, the driving adapter `vulkan` of `presentation`
creates its device itself,
and the configurator depends on no binding.
The configurator hands the event loop of the window
to the driving adapter `vulkan` of `presentation`,
which then holds the loop of the program.
That adapter opens its window through `winit`,
a cross-platform library that creates windows
and manages their event loop ([winit][winit]),
and draws in it through `ash`, a thin binding of Vulkan
that opens the Vulkan loader at run time ([ash][ash]).
Its build script compiles its shaders,
GLSL sources in its directory `shaders/`,
to SPIR-V with glslang, from the development shell
([ADR 0040](../../decisions/0040-write-the-shaders-in-glsl.md)),
and `lints.shaders` compiles them again,
into a directory that it empties first,
and validates what it compiles with spirv-val.
The configurator `batch` runs a session with no person present:
a script writes to the standard input of `standard-streams`
and reads the observations on its standard output.
Both configurators of a session build the simulation
as one writer and a reader of what it publishes,
and hand the writer to the connector `simulation`
of `for-advancing-universes`
and the reader to that of `for-reading-universes`.
The writer is not `Clone`, so its type keeps it one
([ADR 0021](../../decisions/0021-publish-each-change-as-a-committed-revision-with-one-writer.md)).
The configurator `development` is the program
that the commands of the development shell run.

## References

- [ash, the crate documentation][ash]
- [winit, the crate documentation][winit]

[ash]: https://docs.rs/ash/0.38.0/ash/
[winit]: https://docs.rs/winit/latest/winit/
