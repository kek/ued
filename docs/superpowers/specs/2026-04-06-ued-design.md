# ued — Unison Structural Editor

A TUI-based structural editor for Unison program code, built as a Rust host with a Unison command/extension layer.

## Goals

- Structural editing of Unison code — manipulate the AST directly, not characters
- Hybrid text/structural input — type freely, code eagerly snaps into structure
- Integration with UCM (HTTP API, LSP, process management)
- Side-by-side documentation for everything you're working with
- Extensible via Unison itself as the extension language
- Keyboard-first TUI that runs in a terminal

## Architecture

Three-layer design:

```
┌─────────────────────────────────────────────────────┐
│                    TUI (ratatui)                     │
│  Three-column layout: Browser | Editor | Docs+UCM   │
├─────────────────────────────────────────────────────┤
│                    Rust Core                         │
│  AST model, incremental parser, cursor, built-in    │
│  commands, LSP client, UCM HTTP client, UCM process  │
├─────────────────────────────────────────────────────┤
│              Unison Command Layer (IPC)              │
│  Structural transforms, custom commands, extensions  │
└─────────────────────────────────────────────────────┘
```

### TUI Layer

Ratatui + crossterm. Purely presentational — renders the AST, handles input events, manages panel layout.

### Rust Core

Owns the AST, parser, cursor, and all external integrations. This is the authoritative layer. The Unison layer proposes transformations; Rust validates and applies them.

### Unison Command Layer

A separate Unison process communicating via JSON over stdin/stdout pipes. Contains structural transform implementations, user-defined commands, and extensions. The editor works without this layer — built-in Rust commands provide fallback for all core operations.

## AST Model & Incremental Parsing

**Parser:** tree-sitter with the tree-sitter-unison grammar. Provides incremental reparsing on every keystroke, error recovery for partial code, and a concrete syntax tree preserving whitespace and comments.

**Dual representation:** Tree-sitter CST is the source of truth for parsing. A higher-level Rust AST (enums) is derived from it for structural commands. They stay in sync via incremental updates.

**Text fragments:** When the user is typing at an edit point, that position contains a raw text string. Tree-sitter's error recovery keeps the rest of the tree structured. When the text parses into a valid node, it snaps into structure automatically.

**Annotations:** Each AST node carries metadata — source span, type info (from LSP), hash (from UCM), docs availability.

Example AST:

```
Document
├── definition: FunctionDef "factorial"
│   ├── signature: TypeAnnotation
│   │   ├── name: "factorial"
│   │   └── type: Arrow(Nat, Nat)
│   └── body: MatchExpr
│       ├── scrutinee: Var "n"
│       ├── case: MatchCase
│       │   ├── pattern: LiteralPattern(0)
│       │   └── body: Literal(1)
│       └── case: MatchCase
│           ├── pattern: VarPattern "n"
│           └── body: App(...)
└── [text fragment: user is typing here]
```

## Cursor Model & Navigation

**Zipper cursor:** The cursor is a position in the AST represented as a zipper (current node + path to root). Parent/child/sibling navigation is O(1).

**Two seamlessly blended modes:**

- **Structural mode** (default) — cursor highlights an AST node. Arrow keys navigate the tree.
- **Text input mode** — entered when the user starts typing. A text fragment appears at the edit point. Returns to structural mode on Escape or when the text snaps into structure.

**Navigation keys:**

| Key | Action |
|-----|--------|
| Left/Right | Previous/next sibling |
| Up | Parent node |
| Down | First child |
| Tab | Next slot (next leaf in reading order) |
| Shift-Tab | Previous slot |
| Enter | Enter text input at current node |

**Selection:**

- Single node always selected (highlighted)
- Shift + Left/Right extends selection to siblings
- Shift + Up expands selection to parent
- Multiple selected nodes can be acted on as a group

**Visual feedback:**

- Current node highlighted with background + left border
- Breadcrumb path in status bar: `factorial > body > cases > case[0]`
- Type of selected node shown in status bar

## Structural Commands

All commands available through the fuzzy-searchable command palette (Ctrl-P). Frequently-used ones get keyboard shortcuts.

### Wrap/Unwrap

- Wrap in `let ... in` binding
- Wrap in `if ... then [selected] else ...`
- Wrap in `match ... with`
- Wrap in lambda `x -> [selected]`
- Wrap in ability handler `handle [selected] with ...`
- Wrap in parentheses
- Unwrap — remove one layer of wrapping

Each wrap command places the selection inside the new structure and moves the cursor to the first empty slot.

### Extract/Inline

- Extract selection to a new `let` binding above, prompt for name, replace selection with name
- Inline a binding — replace all uses with its definition, remove the binding

### Transform

- Swap sibling nodes (reorder match cases, function arguments)
- Convert `if/else` to/from `match Boolean`
- Add/remove match case
- Add/remove function parameter
- Change type annotation

### Ability-Aware

- Add ability to function signature (when diagnostic says it's missing)
- Scaffold ability handler — generates `handle ... with` and cases for each operation
- Extract effectful code into its own function with correct abilities

### Type-Directed

- At empty slots, completions filtered by expected type (via LSP)
- "Fill hole" — if one well-typed option exists, fill automatically
- Type of selected expression always visible in status bar

### Codebase

- Open definition (fuzzy search via UCM HTTP API)
- View dependents/dependencies
- Browse namespace
- Add/Update current definition to codebase (sends to UCM)

## TUI Layout

Three-column layout:

```
┌──────────┬──────────────────┬──────────────┐
│ Codebase │                  │  Docs        │
│ Browser  │   Code Editor    │  Deps/Depnts │
│          │   (structural)   │  UCM Status  │
│ namespace│                  │  UCM Cmds    │
│ tree     │                  │              │
├──────────┴──────────────────┴──────────────┤
│ MODE │ breadcrumb path   │ type │ Ctrl-P   │
└────────────────────────────────────────────┘
```

### Left Panel: Codebase Browser

- Namespace tree populated via UCM HTTP API
- Icons distinguish terms (lambda) from types (T)
- Recent definitions section
- Fuzzy search at top
- Enter opens definition in editor

### Center: Code Editor

- Structural editing with visual node highlighting
- Command palette floats over the editor when invoked
- Breadcrumb and type info in status bar

### Right Panel: Docs + UCM

Split into togglable sub-sections:

- **Docs** — auto-populated for selected definition via UCM HTTP API
- **Dependencies/Dependents** — navigable lists
- **UCM Status** — typecheck result (green check or errors)
- **UCM Commands** — send add/update inline

### Status Bar

- Current mode: STRUCT or TEXT
- Breadcrumb path through AST
- Type of selected node
- Keybinding hint (Ctrl-P for command palette)

## UCM Integration

### Reading (UCM HTTP API, port 5858)

- Browse namespaces: `GET /api/projects/{proj}/branches/{branch}/list`
- Get definitions: `GET .../getDefinition?names=...`
- Fuzzy find: `GET .../find?query=...`
- Dependencies: `GET .../getDefinitionDependencies`
- Dependents: `GET .../getDefinitionDependents`
- Current context: `GET /api/ucm/current`

Auth token defaults to `codebase`, base URL: `http://127.0.0.1:5858/codebase/api/`

### Writing (scratch file + UCM commands)

1. User edits structurally in the editor
2. Editor renders AST back to Unison source, writes to `.u` scratch file
3. UCM file watcher picks it up, typechecks
4. Typecheck result shown via LSP diagnostics
5. User triggers "Update" from command palette
6. Editor sends `update` to UCM via stdin pipe
7. Codebase browser refreshes

### LSP (port 5757)

- Completions during text input
- Hover info feeds the docs panel
- Diagnostics shown as inline markers on AST nodes
- `unison/editDefinition` to pull definitions for editing
- Go-to-definition for cross-definition navigation

### UCM Process Management

On startup:

1. Check if ports 5858 and 5757 are responding
2. If yes: connect to existing UCM (user runs it separately)
3. If no: spawn `ucm` as child process, capture stdin/stdout

When the editor owns UCM, the right panel's UCM section shows UCM output and accepts commands. When connecting to external UCM, the user runs UCM commands in their own terminal pane.

## Unison Command Layer & Extensions

### IPC Protocol

JSON over stdin/stdout between Rust core and Unison process:

```
Rust → Unison:  { "command": "wrap-in-let", "node": <AST subtree>, "context": <parent info> }
Unison → Rust:  { "result": "ok", "transform": <new AST subtree> }
```

### What lives in Unison

- Structural transform implementations (wrap, unwrap, extract, inline, swap)
- Custom user-defined commands
- Code generation templates (e.g., scaffold handler for ability)
- Analysis commands (e.g., find all uses of an ability)

### What stays in Rust

- Parsing (tree-sitter, performance-critical)
- Rendering (ratatui, must be instant)
- Input handling and cursor movement
- LSP/HTTP clients
- Built-in fallback versions of all core commands

### Extension API

Extensions are Unison functions with a specific signature:

```unison
myExtension : CommandContext -> {IO, Exception} CommandResult
```

`CommandContext` contains: selected AST node(s), surrounding context, type info, codebase access.
`CommandResult` describes: node replacements, insertions, cursor moves, messages.

### Loading Extensions

- Extensions live in a `ued.extensions` namespace in the codebase
- Discovered via UCM HTTP API on startup
- Reloadable from command palette
- Status bar indicates whether the Unison layer is active

### Graceful Degradation

The editor works without the Unison process. Built-in Rust commands handle all core structural operations. The Unison layer adds richer transforms, custom commands, and extensibility.

## Technology Stack

- **Rust** — core editor
- **ratatui** + **crossterm** — TUI rendering and terminal input
- **tree-sitter** + **tree-sitter-unison** — incremental parsing
- **tokio** — async runtime for LSP, HTTP, process management
- **reqwest** or **ureq** — HTTP client for UCM API
- **serde** / **serde_json** — serialization
- **Unison** — command layer and extensions

## Out of Scope

- Multi-file editing (Unison's model is one definition at a time)
- Collaborative editing
- Syntax theme customization (one dark theme to start)
- Plugin distribution system (extensions live in the codebase)
- Mouse support (keyboard-first; mouse can be added later)
