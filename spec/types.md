# Portal Types

There are common type definitions shared between the portals' APIs.  Unlike the
primitive types, these types are not union-backed.  So a `Word` is half the size
of `Size` on 64-bit WebAssembly.

`Vector` — A 4-D floating point vector
  : ```kuru
    struct Vector: (
        # X position (-left +right)
        x: Fp32
        # Y position (-up +down)
        y: Fp32
        # Z position (-back +front)
        z: Fp32
        # W position (0 = vector, 1 = position)
        w: Fp32
    )
    ```

`Dimensions` — A 2-D integer width / height pair
  : ```kuru
    struct Dimensions: (
        w: Half
        h: Half
    )
    ```
