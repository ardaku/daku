# Structures

`List` — Uniform collection of ordered elements
  : ```kuru
    struct List[T]: (
        size: Size
        data: Addr[T]
    )
    ```

`Buff` — Buffer
  : ```kuru
    struct Buff: (
        list: List[Byte]
    )
    ```

`MsgQ` — Message Queue
  : ```kuru
    struct MsgQ: (
        ready: List[Data]
        queue: List[Data :: Daku]
    )
    ```

`Daku` — Daku Message (template)
  : ```kuru
    struct Daku: (
        size: Size
        chan: Size
        data: List[_]
        ...
    )
    ```
