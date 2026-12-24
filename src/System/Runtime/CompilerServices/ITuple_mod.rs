use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ITuple")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ITuple", feature = "System+Runtime+CompilerServices+ITuple")]
    interface ITuple, contract = ITuple_Methods {
        methods {
            virtual(0) fn get_Length() -> i32;
        }
    }
}
