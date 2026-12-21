use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CvarFloatCommand")]
cordl_type! {
    #[il2cpp("", "CvarFloatCommand", feature = "CvarFloatCommand")]
    class CvarFloatCommand: crate::GlobalNamespace::CvarCommand_1<f32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
