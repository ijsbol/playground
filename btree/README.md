# btree

a simple btree in rust.

this uses a `slotmap::SlotMap<slotmap::DefaultKey, Node>` to maintain a persistent node ID irrespective of internal node IDs, labels, new nodes being added, or old nodes being removed.

the alternative to using a `slotmap::SlotMap` would be something akin to a `Vec<Node>` where a given `Node`s ID is its index within the `Vec` - however if you were to combine multiple btrees, or just simply remove a `Node` from an existing btree, we would need to recompute the parent & children node IDs for the entire tree.

using a `slotmap::SlotMap` provides stable IDs that will not be reused (for the lifespan of a `Node`). a `HashMap` could achieve the same provided we control key creation - however `HashMap`s are average `O(1)` with worst-case `O(n)` lookup speed whereas `SlotMap`s are `O(1)` always\*[1].


\*[1] https://docs.rs/slotmap/latest/slotmap/