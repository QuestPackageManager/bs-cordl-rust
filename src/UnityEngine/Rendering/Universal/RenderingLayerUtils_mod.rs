use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderingLayerUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderingLayerUtils", feature = "UnityEngine+Rendering+Universal+RenderingLayerUtils")]
    class RenderingLayerUtils: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+RenderingLayerUtils+Event")]
            pub Event = crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_Event;
            #[cfg(feature = "UnityEngine+Rendering+Universal+RenderingLayerUtils+MaskSize")]
            pub MaskSize = crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize;
        }
        methods {
            static fn CombineRendererEvents(isDeferred: bool, msaaSampleCount: i32, rendererEvent: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_Event, combinedEvent: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_Event>);
            static fn Combine_RenderingLayerUtils_Event_RenderingLayerUtils_Event0(a: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_Event, b: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_Event) -> crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_Event = "Combine";
            static fn Combine_RenderingLayerUtils_MaskSize_RenderingLayerUtils_MaskSize1(a: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize, b: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize) -> crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize = "Combine";
            static fn GetBits(maskSize: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize) -> i32;
            static fn GetFormat(maskSize: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn GetMaskSize(bits: i32) -> crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize;
            static fn RequireRenderingLayers_List_1_RenderingMode__cordl_bool_i32_ByRefMut1(rendererFeatures: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature>>>, renderingMode: crate::UnityEngine::Rendering::Universal::RenderingMode, accurateGbufferNormals: bool, msaaSampleCount: i32, combinedEvent: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_Event>, combinedMaskSize: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize>) -> bool = "RequireRenderingLayers";
            static fn RequireRenderingLayers_UniversalRenderer_List_1_i32_ByRefMut0(universalRenderer: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderer>, rendererFeatures: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature>>>, msaaSampleCount: i32, combinedEvent: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_Event>, combinedMaskSize: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize>) -> bool = "RequireRenderingLayers";
            static fn SetupProperties_CommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, maskSize: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize) = "SetupProperties";
            static fn SetupProperties_RasterCommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, maskSize: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize) = "SetupProperties";
            static fn ToValidRenderingLayers(renderingLayers: u32) -> u32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderingLayerUtils+Event")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderingLayerUtils/Event")]
    enum RenderingLayerUtils_Event: i32 {
        DepthNormalPrePass = 0i32,
        Opaque = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderingLayerUtils+MaskSize")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderingLayerUtils/MaskSize")]
    enum RenderingLayerUtils_MaskSize: i32 {
        Bits16 = 1i32,
        Bits24 = 2i32,
        Bits32 = 3i32,
        Bits8 = 0i32,
    }
}
