use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+XRSystemData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "XRSystemData", feature = "UnityEngine+Rendering+Universal+XRSystemData")]
    class XRSystemData: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub shaders: __il::Gc<crate::UnityEngine::Rendering::Universal::XRSystemData_ShaderResources>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+XRSystemData+ShaderResources")]
            pub ShaderResources = crate::UnityEngine::Rendering::Universal::XRSystemData_ShaderResources;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+XRSystemData+ShaderResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "XRSystemData/ShaderResources", feature = "UnityEngine+Rendering+Universal+XRSystemData+ShaderResources")]
    class XRSystemData_ShaderResources: __il::Il2CppObject {
        fields {
            pub xrOcclusionMeshPS: __il::Gc<crate::UnityEngine::Shader>,
            pub xrMirrorViewPS: __il::Gc<crate::UnityEngine::Shader>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
