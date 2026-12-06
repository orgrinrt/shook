//! A front `claude` whose events differ in whether they block and whether a
//! row on them may run detached.

/// A front `claude` with the door `settings`: `PreToolUse` blocks and a row on
/// it may run detached; `PermissionRequest` blocks and may not; `Stop` does
/// not block and says it may not; `Notification` does not block and may.
pub const CLAUDE: &str = "front = \"claude\"\ndoors = [\"settings\"]\n\
    [events.PreToolUse]\nblocks = true\ndoors = [\"settings\"]\nasync = true\n\
    [events.PermissionRequest]\nblocks = true\ndoors = [\"settings\"]\n\
    [events.Stop]\nblocks = false\ndoors = [\"settings\"]\nasync = false\n\
    [events.Notification]\nblocks = false\ndoors = [\"settings\"]\nasync = true\n";
