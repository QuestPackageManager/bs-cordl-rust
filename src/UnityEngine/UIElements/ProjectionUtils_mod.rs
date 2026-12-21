use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ProjectionUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ProjectionUtils", feature = "UnityEngine+UIElements+ProjectionUtils")]
    class ProjectionUtils: __il::Il2CppObject {
        methods {
            static fn Ortho(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> crate::UnityEngine::Matrix4x4;
        }
    }
}
