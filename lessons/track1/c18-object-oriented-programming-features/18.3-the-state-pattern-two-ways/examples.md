# Examples for 18.3

## Worked example: Encoding states as types

The book first builds this with a Box<dyn State> field that swaps itself on each transition, which is flexible but only checks rules at run time. Turning each state into its own type moves those checks to the compiler, and a draft simply has no content method to call. The trade-off is less flexibility when states are configured at run time.

## Example 1: The blog workflow with trait-object states

Each state decides what its transitions mean: approving a draft does nothing, and only `Published` returns the real content. `Option::take` moves the boxed state out so the consuming `self: Box<Self>` methods can replace it. Mistakes are handled at run time, as with the ignored early `approve`.

## Example 2: Encoding states as types makes invalid calls impossible

In the typestate version, `content` exists only on `Post`, so asking a draft for its content is rejected by the compiler: "no method named `content` found for struct `DraftPost`". Transitions consume the old state, so a draft can't be used after being sent for review either. Remove the offending line and the program compiles and prints the published text.
