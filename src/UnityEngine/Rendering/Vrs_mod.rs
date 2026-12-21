use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Vrs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Vrs", feature = "UnityEngine+Rendering+Vrs")]
    class Vrs: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Vrs+ConversionPassData")]
            pub ConversionPassData = crate::UnityEngine::Rendering::Vrs_ConversionPassData;
            #[cfg(feature = "UnityEngine+Rendering+Vrs+VisualizationPassData")]
            pub VisualizationPassData = crate::UnityEngine::Rendering::Vrs_VisualizationPassData;
        }
        methods {
            static fn ColorMaskTextureToShadingRateImageDispatch(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, sriDestination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, colorMaskSource: __il::Gc<crate::UnityEngine::Texture>, yFlip: bool);
            static fn ColorMaskTextureToShadingRateImage_RTHandle_RTHandle__cordl_bool0(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, sriRtHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, colorMaskRtHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, yFlip: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "ColorMaskTextureToShadingRateImage";
            static fn ColorMaskTextureToShadingRateImage_TextureHandle_TextureHandle_TextureDimension__cordl_bool1(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, sriTextureHandle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, colorMaskHandle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, colorMaskDimension: crate::UnityEngine::Rendering::TextureDimension, yFlip: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "ColorMaskTextureToShadingRateImage";
            static fn ConversionDispatch(cmd: __il::Gc<crate::UnityEngine::Rendering::ComputeCommandBuffer>, conversionPassData: __il::Gc<crate::UnityEngine::Rendering::Vrs_ConversionPassData>);
            static fn DisposeResources();
            static fn InitializeResources();
            static fn IsColorMaskTextureConversionSupported() -> bool;
            static fn IsInitialized() -> bool;
            static fn ShadingRateImageToColorMaskTexture(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, sriTextureHandle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, colorMaskHandle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            static fn ShadingRateImageToColorMaskTextureBlit(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, sriSource: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, colorMaskDestination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Vrs+ConversionPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Vrs/ConversionPassData", feature = "UnityEngine+Rendering+Vrs+ConversionPassData")]
    class Vrs_ConversionPassData: __il::Il2CppObject {
        fields {
            pub sriTextureHandle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub mainTexHandle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub mainTexDimension: crate::UnityEngine::Rendering::TextureDimension,
            pub mainTexLutHandle: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub validatedShadingRateFragmentSizeHandle: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub computeShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelIndex: i32,
            pub scaleBias: crate::UnityEngine::Vector4,
            pub dispatchSize: crate::UnityEngine::Vector2Int,
            pub yFlip: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Vrs+VisualizationPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Vrs/VisualizationPassData", feature = "UnityEngine+Rendering+Vrs+VisualizationPassData")]
    class Vrs_VisualizationPassData: __il::Il2CppObject {
        fields {
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub lut: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub dummy: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub visualizationParams: crate::UnityEngine::Vector4,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
