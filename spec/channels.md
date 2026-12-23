# Channels

A **guest** can send data on a **channel** to the **host** through a
**message**.  There are three types of channels.

## Channel 0

This channel is always open.  It allows the guest to send custom messages to the
host and receive responses through an **event series**.

```kuru
struct ChanZero: (
    size: Size(8)
    chan: Size(0)
    send: Buff
    # Message kind
    kind: Size
    # Event series ready
    evsr: Size
    recv: Buff
)
```

## Portal Channels

Portal channels are optional channels that define standard ways to communicate
between the guest and the host.  A portal channel represents permission to
interface with a specific hardware or operating system component.  The standard
way to allocate portals is with the Daku Custom Section.  Upon instantiating the
guest module, the portals are opened as consecutive channels starting at index 1
which stay open until the guest plugin is stopped.

## Device Channels

Device channels represent a physically or virtually connected device.  They can
be opened or closed.  Opening a device channel happens via an event series.
They are allocated starting after the last portal channel.  A garbage list is
used when a device channel is closed for allocating new channels with the lowest
ID available.
