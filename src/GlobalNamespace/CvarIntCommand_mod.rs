use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CvarIntCommand")]
cordl_type! {
    #[il2cpp("", "CvarIntCommand", feature = "CvarIntCommand")]
    class CvarIntCommand: crate::GlobalNamespace::CvarCommand_1<i32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
