use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ConvertMeshJobData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "ConvertMeshJobData", feature = "UnityEngine+UIElements+UIR+ConvertMeshJobData")]
    struct ConvertMeshJobData {
        fields {
            pub vertSrc: crate::System::IntPtr,
            pub vertDst: crate::System::IntPtr,
            pub vertCount: i32,
            pub transform: crate::UnityEngine::Matrix4x4,
            pub xformClipPages: crate::UnityEngine::Color32,
            pub ids: crate::UnityEngine::Color32,
            pub addFlags: crate::UnityEngine::Color32,
            pub opacityPage: crate::UnityEngine::Color32,
            pub textCoreSettingsPage: crate::UnityEngine::Color32,
            pub usesTextCoreSettings: i32,
            pub textureId: f32,
            pub gradientSettingsIndexOffset: i32,
            pub indexSrc: crate::System::IntPtr,
            pub indexDst: crate::System::IntPtr,
            pub indexCount: i32,
            pub indexOffset: i32,
            pub flipIndices: i32,
            pub forceZ: i32,
            pub positionZ: f32,
            pub remapUVs: i32,
            pub atlasRect: crate::UnityEngine::Rect,
            pub layoutSize: crate::UnityEngine::Vector2,
        }
    }
}
