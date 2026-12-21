use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+AccelerationStructureOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "AccelerationStructureOptions", feature = "UnityEngine+Rendering+UnifiedRayTracing+AccelerationStructureOptions")]
    class AccelerationStructureOptions: __il::Il2CppObject {
        fields {
            pub buildFlags: crate::UnityEngine::Rendering::UnifiedRayTracing::BuildFlags,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
