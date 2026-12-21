use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OccluderDerivedData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OccluderDerivedData", feature = "UnityEngine+Rendering+OccluderDerivedData")]
    struct OccluderDerivedData {
        fields {
            pub viewProjMatrix: crate::UnityEngine::Matrix4x4,
            pub viewOriginWorldSpace: crate::UnityEngine::Vector4,
            pub radialDirWorldSpace: crate::UnityEngine::Vector4,
            pub facingDirWorldSpace: crate::UnityEngine::Vector4,
        }
        methods {
            static fn FromParameters(occluderSubviewUpdate: __il::ByRef<crate::UnityEngine::Rendering::OccluderSubviewUpdate>) -> crate::UnityEngine::Rendering::OccluderDerivedData;
        }
    }
}
