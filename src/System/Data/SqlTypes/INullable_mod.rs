use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+INullable")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "INullable", feature = "System+Data+SqlTypes+INullable")]
    interface INullable {
        methods {
            virtual(0) fn get_IsNull() -> bool;
        }
    }
}
