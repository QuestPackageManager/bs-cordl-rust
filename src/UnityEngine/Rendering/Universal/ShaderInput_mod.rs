use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ShaderInput")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ShaderInput", feature = "UnityEngine+Rendering+Universal+ShaderInput")]
    class ShaderInput: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ShaderInput+LightData")]
            pub LightData = crate::UnityEngine::Rendering::Universal::ShaderInput_LightData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ShaderInput+ShadowData")]
            pub ShadowData = crate::UnityEngine::Rendering::Universal::ShaderInput_ShadowData;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ShaderInput+LightData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ShaderInput/LightData", feature = "UnityEngine+Rendering+Universal+ShaderInput+LightData")]
    struct ShaderInput_LightData {
        fields {
            pub position: crate::UnityEngine::Vector4,
            pub color: crate::UnityEngine::Vector4,
            pub attenuation: crate::UnityEngine::Vector4,
            pub spotDirection: crate::UnityEngine::Vector4,
            pub occlusionProbeChannels: crate::UnityEngine::Vector4,
            pub layerMask: u32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ShaderInput+ShadowData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ShaderInput/ShadowData", feature = "UnityEngine+Rendering+Universal+ShaderInput+ShadowData")]
    struct ShaderInput_ShadowData {
        fields {
            pub worldToShadowMatrix: crate::UnityEngine::Matrix4x4,
            pub shadowParams: crate::UnityEngine::Vector4,
        }
    }
}
