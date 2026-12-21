use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GeometryPoolHandle", feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolHandle")]
    struct GeometryPoolHandle {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle>,
        }
        fields {
            pub index: i32,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle) -> bool;
            inst fn get_valid() -> bool;
        }
    }
}
