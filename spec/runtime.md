# Runtime

The Daku runtime defines how the **host** and **guest** communicate with each
other.  The Daku runtime can be used without the **portal** specification if
desired.  When using Daku, the guest target is a Daku plugin WebAssembly app.

## 32-Bit Runtime

 - Exports 32-bit memory as `m`
 - Exports $queue func as `q`
   - Parameter $ready is `(thread << 16) | ready.size`
   - Returns address to an array of `MsgQ` (sized to the number of async
     threads)

```wat
(module
  (memory (export "m") 1)

  (global $msg_queue i32 (i32.const 1024))

  (func $queue (export "q") (param $ready i32) (result i32)
    (global.get $msg_queue)
  )
)
```

## 64-Bit Runtime

 - Exports 64-bit memory as `m`
 - Exports $queue func as `q`
   - Parameter $ready is `(thread << 32) | ready.size`
   - Returns address to an array of `MsgQ` (sized to the number of async
     threads)

```wat
(module
  (memory (export "m") 1)

  (global $msg_queue i64 (i64.const 1024))

  (func $queue (export "q") (param $ready i64) (result i64)
    (global.get $msg_queue)
  )
)
```

## Plugin Communication Flow

 - **Host** calls **guest's** `q()` func
 - Guest generates **messages** to queue and returns them
 - Host waits for a number of messages to be processed and calls `q()` again
   - Calls `q()` when no more messages can be processed
   - Calls `q()` when the first asynchronous message (and any completed at the
     same time) is ready
 - Guest reads `$ready` and processes the events
 - Guest generates messages to queue in the **message queue** and returns them
 - Continue until host sets the ready list capacity to zero, when the host
   stops running the guest plugin
