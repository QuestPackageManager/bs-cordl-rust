use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CvarBoolCommand")]
cordl_type! {
    #[il2cpp("", "CvarBoolCommand", feature = "CvarBoolCommand")]
    class CvarBoolCommand: crate::GlobalNamespace::CvarCommand_1<bool> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
