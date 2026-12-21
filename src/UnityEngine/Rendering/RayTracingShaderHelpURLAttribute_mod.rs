use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RayTracingShaderHelpURLAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RayTracingShaderHelpURLAttribute", feature = "UnityEngine+Rendering+RayTracingShaderHelpURLAttribute")]
    class RayTracingShaderHelpURLAttribute: crate::UnityEngine::HelpURLAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_URL() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
