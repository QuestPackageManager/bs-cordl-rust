use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+WaitForEndOfFrame")]
cordl_type! {
    #[il2cpp("UnityEngine", "WaitForEndOfFrame", feature = "UnityEngine+WaitForEndOfFrame")]
    class WaitForEndOfFrame: crate::UnityEngine::YieldInstruction {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
