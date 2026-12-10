# Examples for 16.2

## Worked example: Several producers, one consumer

send moves the value into the channel, so the sending thread cannot use it afterwards; the compiler enforces this. The receiver's iterator ends when every sender has been dropped, which is a simple way to know all work is finished. The order between producers is not guaranteed, which is why the example sorts.

## Example 1: Several producers, one consumer

Each producer got its own clone of the transmitter and moved its readings into the channel. Dropping the original `tx` meant that once both producers finished, every transmitter was gone and the receiver's iterator ended. Arrival order depends on timing, so the readings are sorted before printing.

## Example 2: A sent value belongs to the channel

`send` took ownership of `message`, so using it afterwards in the sending thread is a compile error: the receiving thread may already be changing or dropping it. If the sender needs to keep the text, it can send a clone, or print before sending.
