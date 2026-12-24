use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectObject")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectObject", feature = "UnityEngine+VFX+VisualEffectObject")]
    class VisualEffectObject: crate::UnityEngine::Object, contract = VisualEffectObject_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
