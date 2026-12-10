# pacwiz for .NET

A client for the [pacwiz](https://github.com/rootcoder007/pacwiz) program: it starts `pacwiz serve` and talks MCP to it. No dependencies beyond the .NET runtime (8 or later); the pacwiz program must be on `PATH` (or named by `PACWIZ_CORE`).

```csharp
using var p = new Pacwiz.Client();
Console.WriteLine(p.Run("summary(lm(mpg ~ wt, mtcars))").Text);
Console.WriteLine(Pacwiz.Client.Aye("Do lm() and glm() agree on mpg ~ wt?").Text);
```

Conformance: `dotnet run --project Pacwiz.Conformance`. Licence: GPL-3.0-or-later (see LICENSE). Not published yet.
