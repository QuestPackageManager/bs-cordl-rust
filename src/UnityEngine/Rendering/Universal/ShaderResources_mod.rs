use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ShaderResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ShaderResources", feature = "UnityEngine+Rendering+Universal+ShaderResources")]
    class ShaderResources: __il::Il2CppObject {
        fields {
            pub blitPS: __il::Gc<crate::UnityEngine::Shader>,
            pub copyDepthPS: __il::Gc<crate::UnityEngine::Shader>,
            pub screenSpaceShadowPS: __il::Gc<crate::UnityEngine::Shader>,
            pub samplingPS: __il::Gc<crate::UnityEngine::Shader>,
            pub stencilDeferredPS: __il::Gc<crate::UnityEngine::Shader>,
            pub fallbackErrorPS: __il::Gc<crate::UnityEngine::Shader>,
            pub fallbackLoadingPS: __il::Gc<crate::UnityEngine::Shader>,
            pub materialErrorPS: __il::Gc<crate::UnityEngine::Shader>,
            pub coreBlitPS: __il::Gc<crate::UnityEngine::Shader>,
            pub coreBlitColorAndDepthPS: __il::Gc<crate::UnityEngine::Shader>,
            pub blitHDROverlay: __il::Gc<crate::UnityEngine::Shader>,
            pub cameraMotionVector: __il::Gc<crate::UnityEngine::Shader>,
            pub screenSpaceLensFlare: __il::Gc<crate::UnityEngine::Shader>,
            pub dataDrivenLensFlare: __il::Gc<crate::UnityEngine::Shader>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
