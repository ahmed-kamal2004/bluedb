pub enum BlueDbError {
    UnAvailableMemoryError,
    BufPoolStartupError,
    InternalError,
    PageLookupError,
}

pub enum OperatorError {
    ExecutionError,
}
