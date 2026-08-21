# The plugin seam is the framework, not the language

Domain findings are produced by Framework Detectors — pluggable units each scoped to a single
framework's conventions — rather than by per-language analyzers.

The obvious design is one plugin per language, but the variance is not in the language. Locating
HTTP routes in ASP.NET MVC (`[HttpGet]` attributes), ASP.NET Minimal APIs (`app.MapGet(...)`),
NestJS (`@Get()` decorators), Express (`app.get(...)`), and Next.js (filesystem layout, no code at
all) are five unrelated problems, two of which share a language and one of which needs no parsing.
A per-language seam forces those five into one plugin and gives the ecosystem nothing to extend
along the axis that actually varies.

A Detector therefore declares the signals that activate it — a language, a package reference, a
file convention — and runs only when the repository matches, which also keeps a filesystem-only
Detector from paying for a parse it does not need.
