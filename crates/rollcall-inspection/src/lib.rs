#[cfg(any(windows, test))]
mod raw;
#[cfg(windows)]
mod reader;
#[cfg(any(windows, test))]
mod translate;

#[cfg(windows)]
#[must_use]
pub fn inspect() -> rollcall_core::detection::snapshot::Inspection {
    todo!()
}
