use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderingData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderingData", feature = "UnityEngine+Rendering+Universal+UniversalRenderingData")]
    class UniversalRenderingData: crate::UnityEngine::Rendering::ContextItem {
        fields {
            pub cullResults: crate::UnityEngine::Rendering::CullingResults,
            pub supportsDynamicBatching: bool,
            pub perObjectData: crate::UnityEngine::Rendering::PerObjectData,
            pub _renderingMode_k__BackingField: crate::UnityEngine::Rendering::Universal::RenderingMode,
            pub _prepassLayerMask_k__BackingField: crate::UnityEngine::LayerMask,
            pub _opaqueLayerMask_k__BackingField: crate::UnityEngine::LayerMask,
            pub _transparentLayerMask_k__BackingField: crate::UnityEngine::LayerMask,
            pub _stencilLodCrossFadeEnabled_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            virtual(4) fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_opaqueLayerMask() -> crate::UnityEngine::LayerMask;
            inst fn get_prepassLayerMask() -> crate::UnityEngine::LayerMask;
            inst fn get_renderingMode() -> crate::UnityEngine::Rendering::Universal::RenderingMode;
            inst fn get_stencilLodCrossFadeEnabled() -> bool;
            inst fn get_transparentLayerMask() -> crate::UnityEngine::LayerMask;
            inst fn set_opaqueLayerMask(value: crate::UnityEngine::LayerMask);
            inst fn set_prepassLayerMask(value: crate::UnityEngine::LayerMask);
            inst fn set_renderingMode(value: crate::UnityEngine::Rendering::Universal::RenderingMode);
            inst fn set_stencilLodCrossFadeEnabled(value: bool);
            inst fn set_transparentLayerMask(value: crate::UnityEngine::LayerMask);
        }
    }
}
