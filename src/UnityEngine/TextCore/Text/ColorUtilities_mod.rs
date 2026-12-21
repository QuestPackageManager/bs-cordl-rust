use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+ColorUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "ColorUtilities", feature = "UnityEngine+TextCore+Text+ColorUtilities")]
    class ColorUtilities: __il::Il2CppObject {
        methods {
            static fn CompareColors(a: crate::UnityEngine::Color32, b: crate::UnityEngine::Color32) -> bool;
            static fn MultiplyColors(c1: crate::UnityEngine::Color32, c2: crate::UnityEngine::Color32) -> crate::UnityEngine::Color32;
        }
    }
}
