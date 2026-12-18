# Design decisions in context

Consult these examples when responsibility ownership, reuse, or abstraction is disputed. Use the project's terminology and language idioms. These are decision examples, not mandatory class structures.

## Same knowledge or similar text?

Two checkout paths apply the same confirmed discount policy and must change together. Give that policy one owner and route both paths through its contract. Preserve rounding and eligibility rules, and verify both callers.

A tax rate and a retry limit currently have the same numeric value. Their reasons for changing differ. Combining them into one constant would couple unrelated concepts. DRY applies to knowledge; it is not a request to eliminate every repeated token.

## Who owns the rule?

An order knows its line items and must enforce their consistency. Compute a domain total where its inputs and invariant can remain cohesive. Keep request parsing and HTTP response construction outside that calculation. A separate persistence adapter may be justified to avoid coupling the rule to database mechanics.

Information Expert is a starting point, not permission to put every operation on a data-holding entity. Consider Creator and Controller for lifecycle and coordination, then evaluate cohesion and coupling. Pure Fabrication, Indirection, Protected Variations, and Polymorphism are useful when they resolve a real conflict.

## A contract worth separating

A report uses a clock to decide whether a record is expired. A clock dependency can make time behavior explicit and testable even when production has one implementation. Conversely, an interface that only repeats one class's methods may add maintenance without isolating a meaningful boundary. Count the behavior and dependency isolated, not implementations alone.

An implementation that throws for an operation its interface promises violates the consumer's behavioral expectations. Narrow the contract or choose a compatible collaboration. An inheritance hierarchy with forbidden inherited operations is not repaired by adding another abstraction above it.

## State and effect

A debit and its ledger entry must commit together. A cleaner-looking split into two independently committed commands loses the invariant. Specify atomicity and recovery before extracting functions. If an external effect cannot share that transaction, model the intermediate state and recovery explicitly rather than claiming atomicity.

Choose a design by the required behavior, clarity of ownership, and cost of likely change. KISS and YAGNI support a concrete design; they do not justify skipping error semantics, domain rules, or necessary boundaries.
