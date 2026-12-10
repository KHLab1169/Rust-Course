# Examples for W3.2

## Worked example: Testing patterns natively

Known patterns make perfect test oracles. A blinker returns to its start every two generations, and a glider reappears one cell down and right every four. These tests run natively in milliseconds, long before any browser is involved.

## Example 1: Known patterns prove the simulation correct

The block stayed still, the blinker flipped between horizontal and vertical, and the glider moved exactly one cell down and right every four generations. On a 6×6 torus, 24 generations carry the glider all the way around and back to its starting cells, which only works if wrap-around neighbour counting is right on every edge.

## Example 2: Inserting a pattern from RLE and watching it run

The RLE string `bo$2bo$3o!` (dead-alive, two dead then alive, three alive) decoded into a glider and was stamped onto the grid. Four generations later the same shape sits one cell further down and right. The two buffers are swapped after every step, so the simulation allocates nothing while it runs, which matters at 60 frames per second.
