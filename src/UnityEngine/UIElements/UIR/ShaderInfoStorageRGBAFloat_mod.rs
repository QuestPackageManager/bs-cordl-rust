use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ShaderInfoStorageRGBAFloat")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "ShaderInfoStorageRGBAFloat", feature = "UnityEngine+UIElements+UIR+ShaderInfoStorageRGBAFloat")]
    class ShaderInfoStorageRGBAFloat: crate::UnityEngine::UIElements::UIR::ShaderInfoStorage_1<crate::UnityEngine::Color> {
        methods {
            ctor fn New(initialSize: i32, maxSize: i32);
            inst fn _ctor(initialSize: i32, maxSize: i32) = ".ctor";
        }
    }
}
