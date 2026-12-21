use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+WaitForFixedUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine", "WaitForFixedUpdate", feature = "UnityEngine+WaitForFixedUpdate")]
    class WaitForFixedUpdate: crate::UnityEngine::YieldInstruction {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
