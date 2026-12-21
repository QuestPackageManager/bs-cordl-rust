use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Handles")]
cordl_type! {
    #[il2cpp("System", "Handles")]
    enum Handles: i32 {
        STD_ERROR = -12i32,
        STD_INPUT = -10i32,
        STD_OUTPUT = -11i32,
    }
}
