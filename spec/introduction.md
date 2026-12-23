# Introduction

Daku is an asynchronous host interface abstraction API for WebAssembly plugins,
drivers, applications, and more!  

## Daku Specification v1.0.0 (draft)

The current version of Daku targets the full [WebAssembly 3.0 spec] without any
non-standard or experimental features (both 32 and 64-bit WebAssembly are
supported).

## Related Projects

 - [Ardaku] will be an engine you can use for running Daku modules on either
   wasmtime or wasmi
 - [Nucleide] will be a WebAssembly custom section specification for Daku apps

[WebAssembly 3.0 spec]: https://webassembly.github.io/spec/core/
[Ardaku]: https://github.com/ardaku/ardaku
[Nucleide]: https://github.com/ardaku/nucleide
