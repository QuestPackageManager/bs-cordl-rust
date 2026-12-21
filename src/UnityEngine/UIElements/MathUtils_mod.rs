use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MathUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MathUtils", feature = "UnityEngine+UIElements+MathUtils")]
    class MathUtils: __il::Il2CppObject {
        methods {
            static fn PostApply2DOffset(m: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, p: crate::UnityEngine::Vector2) -> crate::UnityEngine::Matrix4x4;
            static fn PreApply2DOffset(m: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, p: crate::UnityEngine::Vector2) -> crate::UnityEngine::Matrix4x4;
        }
    }
}
