use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RayTracingShader")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RayTracingShader", feature = "UnityEngine+Rendering+RayTracingShader")]
    class RayTracingShader: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
