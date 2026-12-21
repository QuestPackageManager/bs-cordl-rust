use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolEntryInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GeometryPoolEntryInfo", feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolEntryInfo")]
    struct GeometryPoolEntryInfo {
        fields {
            pub valid: bool,
            pub refCount: u32,
        }
        methods {
            static fn NewDefault() -> crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolEntryInfo;
        }
    }
}
