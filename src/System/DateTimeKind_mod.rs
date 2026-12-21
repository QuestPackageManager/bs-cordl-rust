use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DateTimeKind")]
cordl_type! {
    #[il2cpp("System", "DateTimeKind")]
    enum DateTimeKind: i32 {
        Local = 2i32,
        Unspecified = 0i32,
        Utc = 1i32,
    }
}
