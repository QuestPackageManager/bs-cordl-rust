use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXRuntimeResources")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXRuntimeResources", feature = "UnityEngine+VFX+VFXRuntimeResources")]
    class VFXRuntimeResources: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_SDFRayMapCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_SDFNormalsCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_SDFRayMapShader: __il::Gc<crate::UnityEngine::Shader>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_runtimeResources() -> __il::Gc<crate::UnityEngine::VFX::VFXRuntimeResources>;
            inst fn get_sdfNormalsCS() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_sdfRayMapCS() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_sdfRayMapShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn set_sdfNormalsCS(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_sdfRayMapCS(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_sdfRayMapShader(value: __il::Gc<crate::UnityEngine::Shader>);
        }
    }
}
