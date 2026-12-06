//! A `Budget` holds at least a second because nothing outside the crate builds
//! one but reading it: its field is private and it has no constructor.

use core::num::NonZeroU32;

use shook_schema::Budget;

fn main() {
    let _none = Budget {
        secs: NonZeroU32::MIN,
    };
}
