use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RangeKey")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RangeKey", feature = "UnityEngine+Rendering+RangeKey")]
    struct RangeKey {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::RangeKey>,
        }
        fields {
            pub layer: u8,
            pub renderingLayerMask: u32,
            pub motionMode: crate::UnityEngine::MotionVectorGenerationMode,
            pub shadowCastingMode: crate::UnityEngine::Rendering::ShadowCastingMode,
            pub staticShadowCaster: bool,
            pub rendererPriority: i32,
            pub supportsIndirect: bool,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Rendering::RangeKey) -> bool;
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
