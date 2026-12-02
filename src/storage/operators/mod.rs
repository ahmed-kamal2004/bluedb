pub mod seqscan;

// In databases, Query execution is handled like a hierarchy, hierarchy of operators, it is like a tree
// communication between operators can be one of 3 models
// - Iterator model, which I don't like because of the many function calls
// - materialization model, where the whole data are sent at once between operators
// - vectorized model, where data are sent as batches and I fuckin love it and will choose it.

// Most of the time, we can have 2 types of operators, the first is vectorized, while the other needs to collect the whole before generating output
// like an aggregation operator which needs to see all input before producing output

// Types of operators we can have are
// - Scan (Seq Scan - Index Scan)
// - Join (Nested Loop Join - Hash Join - Merge Join)
// - Aggregation (Hash Aggregation)
// - Projection (Column Projection)
