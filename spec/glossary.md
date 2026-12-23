# Glossary

Guest
  : A program that interfaces with the Daku API.

Host
  : The program that embeds the **guest**.

Message
  : A message is a data structure that is sent from the **guest** to the
    **host**.  Messages themselves are synchronous, although a number of
    **events** may become ready as a result of a message.  A new message is
    required to cancel further **events**.

Message Queue
  : A message queue is a data structure containing multiple **messages** which
    are sent from the **guest** to the **host** all at once.

Event
  : A data structure shared from the **host** to the **guest** as the result of
    an asynchronous trigger, and sent back to the **host** once the
    **message queue** is sent.

Event Series
  : An unbounded series of **events** that starts and stops triggering based on
    messages; a data structure that seriates events.

Stream
   : An **Event Series** that transfers data from the **host** to the **guest**

Sink
   : An **Event Series** that transfers data from the **guest** to the **host**

Channel
   : A channel is a unique index to receives **messages** from the **guest**.
     Different channels take different messages.

Portal
   : A portal is a defined **message** API with optional **event series** for
     facilitating the **guest** interacting with the **host**.
