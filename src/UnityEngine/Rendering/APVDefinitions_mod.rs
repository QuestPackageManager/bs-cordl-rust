use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+APVDefinitions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "APVDefinitions", feature = "UnityEngine+Rendering+APVDefinitions")]
    class APVDefinitions: __il::Il2CppObject {
        consts {
            probeValidityThreshold: f32 = 0.05f32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
