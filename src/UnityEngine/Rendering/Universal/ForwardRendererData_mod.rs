use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ForwardRendererData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ForwardRendererData", feature = "UnityEngine+Rendering+Universal+ForwardRendererData")]
    class ForwardRendererData: crate::UnityEngine::Rendering::Universal::ScriptableRendererData, marker = UnityObject {
        fields {
            pub shaders: __il::Gc<crate::UnityEngine::Rendering::Universal::ForwardRendererData_ShaderResources>,
            pub postProcessData: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>,
            pub xrSystemData: __il::Gc<crate::UnityEngine::Rendering::Universal::XRSystemData>,
            pub m_OpaqueLayerMask: crate::UnityEngine::LayerMask,
            pub m_TransparentLayerMask: crate::UnityEngine::LayerMask,
            pub m_DefaultStencilState: __il::Gc<crate::UnityEngine::Rendering::Universal::StencilStateData>,
            pub m_ShadowTransparentReceive: bool,
            pub m_RenderingMode: crate::UnityEngine::Rendering::Universal::RenderingMode,
            pub m_DepthPrimingMode: crate::UnityEngine::Rendering::Universal::DepthPrimingMode,
            pub m_AccurateGbufferNormals: bool,
            pub m_ClusteredRendering: bool,
            pub m_TileSize: crate::UnityEngine::Rendering::Universal::TileSize,
        }
        consts {
            k_ErrorMessage: &'static str = "ForwardRendererData has been deprecated. Use UniversalRendererData instead";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ForwardRendererData+ShaderResources")]
            pub ShaderResources = crate::UnityEngine::Rendering::Universal::ForwardRendererData_ShaderResources;
        }
        methods {
            virtual(8) fn Create() -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_accurateGbufferNormals() -> bool;
            inst fn get_defaultStencilState() -> __il::Gc<crate::UnityEngine::Rendering::Universal::StencilStateData>;
            inst fn get_opaqueLayerMask() -> crate::UnityEngine::LayerMask;
            inst fn get_renderingMode() -> crate::UnityEngine::Rendering::Universal::RenderingMode;
            inst fn get_shadowTransparentReceive() -> bool;
            inst fn get_transparentLayerMask() -> crate::UnityEngine::LayerMask;
            inst fn set_accurateGbufferNormals(value: bool);
            inst fn set_defaultStencilState(value: __il::Gc<crate::UnityEngine::Rendering::Universal::StencilStateData>);
            inst fn set_opaqueLayerMask(value: crate::UnityEngine::LayerMask);
            inst fn set_renderingMode(value: crate::UnityEngine::Rendering::Universal::RenderingMode);
            inst fn set_shadowTransparentReceive(value: bool);
            inst fn set_transparentLayerMask(value: crate::UnityEngine::LayerMask);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ForwardRendererData+ShaderResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ForwardRendererData/ShaderResources", feature = "UnityEngine+Rendering+Universal+ForwardRendererData+ShaderResources")]
    class ForwardRendererData_ShaderResources: __il::Il2CppObject {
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
            pub cameraMotionVector: __il::Gc<crate::UnityEngine::Shader>,
            pub objectMotionVector: __il::Gc<crate::UnityEngine::Shader>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
