# Primitives

The Daku API has one main primitive which is `Data`; a type that holds 32
arbitrary bits on wasm32 and 64 arbitrary bits on wasm64.

Interpretations of this type can be represented as a union of these variants:

`Addr[T]`
  : 32-bit (wasm32) or 64-bit (wasm64) pointer address to `T`

`Size`
  : 32-bit (wasm32) or 64-bit (wasm64) integer

`Word`
  : 32-bit integer

`Half`
  : 16-bit integer

`Byte`
  : 8-bit integer

`Nybl`
  : 4-bit integer

`Bool`
  : 1-bit integer

`Real`
  : 32-bit floating point (`Word(-1).Data().Real()` is only valid NaN
    representation)
