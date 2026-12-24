use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXRenderer", feature = "UnityEngine+VFX+VFXRenderer")]
    class VFXRenderer: crate::UnityEngine::Renderer, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
