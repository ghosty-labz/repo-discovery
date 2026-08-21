# The Fact Set schema, v0.1.0

**Status: on paper. Nothing implements this yet.**

Written during M1, reviewed against real framework cases during M2, implemented by the oxc Frontend
in M5 and by Roslyn in M7. It is written now, ahead of any parser, because it is the hardest
contract in the design and the moment to be wrong about it is while nothing depends on it — see
*Ordering principle* in [PLAN.md](./PLAN.md).

A **Fact Set** is the normalized, language-agnostic description of one source file, and the only
thing that crosses the plugin boundary (ADR-0003). A syntax tree never does. Everything a Framework
Detector is able to conclude, it concludes from these fields; a framework needing something
unmodelled here requires extending this schema rather than a cleverer plugin, which is the cost
ADR-0003 accepts and the reason this document exists.

## Versioning

Every Fact Set carries `fact_set_schema_version`. The host **refuses** a plugin whose major version
does not match its own rather than limping along against a partial contract (ADR-0003). While at
`0.x`, the minor version is the compatibility unit and is treated as major.

## Shape

One Fact Set per source file. Fields are never absent: a file with no imports carries `"imports":
[]`, in keeping with ADR-0005 one level down.

```jsonc
{
  "fact_set_schema_version": "0.1.0",
  "path": "src/Billing.Api/Controllers/OrdersController.cs", // repository-relative, forward-slashed
  "language": "csharp",                                      // csharp | typescript | javascript
  "frontend": { "name": "roslyn", "version": "0.1.0", "mode": "syntax" },
  "scope": "Billing.Api.Controllers",  // C# namespace; "" for a TS module
  "parse": { "status": "parsed" },     // or { "status": "failed", "reason": "…" } with empty facts
  "imports": [ /* Import */ ],
  "types": [ /* TypeDeclaration */ ],
  "functions": [ /* Function — module-level only; methods live on their type */ ],
  "calls": [ /* Call — module-level only; calls inside a body live on that body */ ],
  "string_literals": [ /* StringLiteral */ ]
}
```

`frontend.mode` is `syntax` or `semantic`. In `syntax` mode — the default for Roslyn (ADR-0004) —
type names are as written in the file. In `semantic` mode they are fully qualified. A Detector that
matches on a name must accept both forms; this is stated here rather than discovered later.

### Location

Every fact carries `"location": { "start_line": 42, "start_column": 5, "end_line": 48, "end_column":
6 }`, 1-based, so a Finding built from it can produce checkable Evidence.

### Import

```jsonc
{
  "source": "@nestjs/common",   // module specifier, or C# namespace
  "kind": "module",             // module (TS/JS import) | namespace (C# using) | require
  "names": [ { "imported": "Get", "local": "Get" } ],
  "default_import": null,       // local name, or null
  "wildcard": false,            // import * as x / using static
  "alias": null,                // C# using alias
  "location": { }
}
```

Imports are what activate a Detector cheaply: `express` in the imports of any file in a Project is
the signal that makes the Express Detector worth running (ADR-0002).

### TypeDeclaration

```jsonc
{
  "name": "OrdersController",
  "qualified_name": "Billing.Api.Controllers.OrdersController",
  "kind": "class",              // class | interface | struct | record | enum | type_alias
  "base_types": ["ControllerBase"],   // as written in syntax mode; qualified in semantic mode
  "attributes": [ /* Attribute */ ],  // C# attributes and TS/JS decorators, one field
  "modifiers": ["public", "partial"],
  "exported": true,             // TS: exported from the module. C#: public or internal
  "is_default_export": false,
  "members": [ /* Function | Property */ ],
  "location": { }
}
```

C# attributes and TypeScript decorators share one field deliberately: `[ApiController]` and
`@Controller()` are the same fact wearing different syntax, and a Detector that had to ask which
language it was reading would be a per-language plugin in disguise.

### Attribute

```jsonc
{
  "name": "Route",                                 // as written, without the Attribute suffix
  "qualified_name": "Microsoft.AspNetCore.Mvc.RouteAttribute",  // semantic mode only, else null
  "arguments": [ /* Argument */ ],                 // positional, in order
  "named_arguments": { "Name": { "kind": "string", "value": "orders-by-id" } },
  "location": { }
}
```

### Function

Covers methods, constructors, module-level functions and named arrow functions.

```jsonc
{
  "name": "GetById",
  "kind": "method",             // method | constructor | function | arrow_function | accessor
  "attributes": [ /* Attribute */ ],
  "parameters": [
    { "name": "id", "type": "int", "attributes": [ { "name": "FromRoute" } ] }
  ],
  "return_type": "Task<IActionResult>",   // as written; null where the language has none
  "modifiers": ["public", "async"],
  "exported": false,
  "is_default_export": false,
  "calls": [ /* Call — every call lexically inside this body */ ],
  "location": { }
}
```

A call appears exactly once, on its nearest enclosing body, or in the file's `calls` when it has
none. Nesting rather than a flat list with a back-pointer is what lets an Express Detector read
`app.get(…)` at module scope without walking every call in the file.

### Call

```jsonc
{
  "callee": {
    "path": ["app", "get"],     // dotted path as written, receiver first
    "receiver_kind": "identifier",  // identifier | member | call (chaining) | this | none
    "name": "get"               // final segment
  },
  "arguments": [ /* Argument */ ],
  "type_arguments": ["OrderDto"],   // generic arguments as written
  "location": { }
}
```

`receiver_kind: "call"` is what makes `router.route("/orders").get(handler)` representable; the
receiver's own Call fact is present in the same list, so a Detector can join them by location.

### Argument

A deliberately shallow value model. Anything not covered is `{"kind": "other"}` — the Fact Set
records that an argument was there without pretending to know what it was.

```jsonc
{ "kind": "string",     "value": "/orders/{id}" }
{ "kind": "number",     "value": 30 }
{ "kind": "boolean",    "value": true }
{ "kind": "null" }
{ "kind": "identifier", "name": "handler" }
{ "kind": "member",     "path": ["HttpMethods", "Get"] }
{ "kind": "function",   "name": null, "calls": [ /* Call */ ] }   // inline handler
{ "kind": "object",     "entries": { "path": { "kind": "string", "value": "orders" } } }
{ "kind": "array",      "items": [ /* Argument */ ] }
{ "kind": "template",   "value": "/orders/${id}", "parts": ["/orders/", null] }
{ "kind": "other" }
```

### StringLiteral

Every string literal in the file, including those already appearing as arguments — Resource
detection reads connection strings and base addresses that are assigned, not passed.

```jsonc
{
  "value": "Server=db;Database=Billing;",
  "enclosing": "OrdersController.GetById",   // nearest named body, or null
  "truncated": false,                        // true when longer than 4096 characters
  "location": { }
}
```

## Worked examples

The five cases that motivate ADR-0002, checked against the fields above. These are the cases M2
reviews; each is written out here so the review has something concrete to fail against.

**ASP.NET MVC** — `[ApiController]` and `[Route("api/[controller]")]` on the TypeDeclaration,
`[HttpGet("{id}")]` on the Function. Entry Point kind `http_route`, template composed from the two
attributes, name from `qualified_name` plus the method name.

**ASP.NET Minimal APIs** — `app.MapGet("/orders/{id}", handler)` in `Program.cs` top-level
statements. There is no enclosing type or method, so the Roslyn Frontend must place these in the
file's module-level `calls`. **This is a real obligation on the Frontend, not a free consequence of
the schema**, and is called out in the risks below.

**NestJS** — `@Controller("orders")` on the TypeDeclaration, `@Get(":id")` on the Function.
Identical shape to MVC through the shared `attributes` field, which is the point.

**Express** — `app.get("/orders/:id", handler)` at module scope: a module-level Call with
`callee.path` of `["app", "get"]` and a string first argument. The Detector's activation signal is
the `express` import.

**Next.js** — filesystem layout. `app/orders/[id]/route.ts` exporting `async function GET` is an
Entry Point that needs the file path and one exported Function fact; the pages router needs no facts
at all, only the paths of files no Frontend parsed, which ADR-0003 already requires the host to
deliver alongside the Fact Sets.

## Deliberately not modelled

Control flow, expression trees, assignments other than through string literals, type resolution
beyond names, generic instantiation, comments, and anything requiring dataflow. Each was considered
and refused: a Detector that needs them is asking for a syntax tree, and the answer to that is
ADR-0003.

## Known risks, to be settled in M2

1. **Attribute inheritance across files.** An MVC controller inheriting `[Route]` from a base class
   declared elsewhere. `base_types` gives a Detector the name to join on, and ADR-0003 already
   delivers a whole Project at a time, so the join is possible — but in `syntax` mode the base name
   is unqualified and the join is a guess. Either Detectors accept that, or `--semantic` becomes
   load-bearing for MVC.
2. **Top-level statements in C#.** Minimal APIs live there, and Roslyn models them as a synthesized
   class. The Frontend must flatten them into module-level `calls`, and the schema must not make
   that awkward.
3. **Chained builders.** `services.AddDbContext<T>().AddScoped<U>()` and Express `router.route()`
   chains rely on `receiver_kind: "call"` plus a location join. If M2 finds that clumsy, an explicit
   `receiver_call_index` is the obvious repair.
4. **String literal volume.** A large generated file can carry tens of thousands of literals.
   Truncation at 4096 characters is specified; a per-file cap may also be needed, and if so it must
   be visible in the Fact Set rather than silent.
5. **`kind: "other"` frequency.** If real Detectors hit it often, the value model is too shallow and
   the repair belongs in this schema, before M5 implements it.
