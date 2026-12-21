use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+InsertionBehavior")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "InsertionBehavior")]
    enum InsertionBehavior: u8 {
        None = 0u8,
        OverwriteExisting = 1u8,
        ThrowOnExisting = 2u8,
    }
}
