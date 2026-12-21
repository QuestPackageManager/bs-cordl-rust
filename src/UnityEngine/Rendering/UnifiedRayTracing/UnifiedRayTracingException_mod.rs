use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+UnifiedRayTracingException")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "UnifiedRayTracingException", feature = "UnityEngine+Rendering+UnifiedRayTracing+UnifiedRayTracingException")]
    class UnifiedRayTracingException: crate::System::Exception, fields_at = 0x8c {
        fields {
            pub _errorCode_k__BackingField: crate::UnityEngine::Rendering::UnifiedRayTracing::UnifiedRayTracingError,
        }
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>, errorCode: crate::UnityEngine::Rendering::UnifiedRayTracing::UnifiedRayTracingError);
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>, errorCode: crate::UnityEngine::Rendering::UnifiedRayTracing::UnifiedRayTracingError) = ".ctor";
            inst fn get_errorCode() -> crate::UnityEngine::Rendering::UnifiedRayTracing::UnifiedRayTracingError;
            inst fn set_errorCode(value: crate::UnityEngine::Rendering::UnifiedRayTracing::UnifiedRayTracingError);
        }
    }
}
