use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+TextureDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "TextureDesc", feature = "UnityEngine+Rendering+RenderGraphModule+TextureDesc")]
    struct TextureDesc {
        fields {
            pub sizeMode: crate::UnityEngine::Rendering::RenderGraphModule::TextureSizeMode,
            pub width: i32,
            pub height: i32,
            pub slices: i32,
            pub scale: crate::UnityEngine::Vector2,
            pub func: __il::Gc<crate::UnityEngine::Rendering::ScaleFunc>,
            pub format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub filterMode: crate::UnityEngine::FilterMode,
            pub wrapMode: crate::UnityEngine::TextureWrapMode,
            pub dimension: crate::UnityEngine::Rendering::TextureDimension,
            pub enableRandomWrite: bool,
            pub useMipMap: bool,
            pub autoGenerateMips: bool,
            pub isShadowMap: bool,
            pub anisoLevel: i32,
            pub mipMapBias: f32,
            pub msaaSamples: crate::UnityEngine::Rendering::MSAASamples,
            pub bindTextureMS: bool,
            pub useDynamicScale: bool,
            pub useDynamicScaleExplicit: bool,
            pub memoryless: crate::UnityEngine::RenderTextureMemoryless,
            pub vrUsage: crate::UnityEngine::VRTextureUsage,
            pub enableShadingRate: bool,
            pub name: __il::Gc<__il::Il2CppString>,
            pub fastMemoryDesc: crate::UnityEngine::Rendering::RenderGraphModule::FastMemoryDesc,
            pub fallBackToBlackTexture: bool,
            pub disableFallBackToImportedTexture: bool,
            pub clearBuffer: bool,
            pub clearColor: crate::UnityEngine::Color,
            pub discardBuffer: bool,
        }
        methods {
            inst fn CalculateFinalDimensions() -> crate::UnityEngine::Vector2Int;
            virtual(2) fn GetHashCode() -> i32;
            inst fn InitDefaultValues(dynamicResolution: bool, xrReady: bool);
            inst fn _ctor_RenderTexture5(input: __il::Gc<crate::UnityEngine::RenderTexture>) = ".ctor";
            inst fn _ctor_RenderTextureDescriptor4(input: crate::UnityEngine::RenderTextureDescriptor) = ".ctor";
            inst fn _ctor_ScaleFunc__cordl_bool__cordl_bool2(func: __il::Gc<crate::UnityEngine::Rendering::ScaleFunc>, dynamicResolution: bool, xrReady: bool) = ".ctor";
            inst fn _ctor_TextureDesc3(input: crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc) = ".ctor";
            inst fn _ctor_Vector2__cordl_bool__cordl_bool1(scale: crate::UnityEngine::Vector2, dynamicResolution: bool, xrReady: bool) = ".ctor";
            inst fn _ctor_i32_i32__cordl_bool__cordl_bool0(width: i32, height: i32, dynamicResolution: bool, xrReady: bool) = ".ctor";
            inst fn get_colorFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            inst fn get_depthBufferBits() -> crate::UnityEngine::Rendering::DepthBits;
            inst fn set_colorFormat(value: crate::UnityEngine::Experimental::Rendering::GraphicsFormat);
            inst fn set_depthBufferBits(value: crate::UnityEngine::Rendering::DepthBits);
        }
    }
}
