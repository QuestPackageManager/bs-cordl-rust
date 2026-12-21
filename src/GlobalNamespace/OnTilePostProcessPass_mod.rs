use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OnTilePostProcessPass")]
cordl_type! {
    #[il2cpp("", "OnTilePostProcessPass", feature = "OnTilePostProcessPass")]
    class OnTilePostProcessPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass, fields_at = 0x5c {
        fields {
            pub m_UseMultisampleShaderResolve: bool,
            pub m_UseTextureReadFallback: bool,
            pub m_UserLut: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_OnTileUberMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_DitheringTextureIndex: i32,
            pub m_PostProcessData: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>,
        }
        consts {
            m_FallbackPassName: &'static str = "On Tile Post Processing (sampling fallback) ";
            m_PassName: &'static str = "On Tile Post Processing";
        }
        types {
            #[cfg(feature = "OnTilePostProcessPass+PassData")]
            pub PassData = crate::GlobalNamespace::OnTilePostProcessPass_PassData;
            #[cfg(feature = "OnTilePostProcessPass+ShaderConstants")]
            pub ShaderConstants = crate::GlobalNamespace::OnTilePostProcessPass_ShaderConstants;
            #[cfg(feature = "OnTilePostProcessPass+UberShaderPasses")]
            pub UberShaderPasses = crate::GlobalNamespace::OnTilePostProcessPass_UberShaderPasses;
        }
        methods {
            inst fn Dispose();
            static fn ExecuteFBFetchPass(data: __il::Gc<crate::GlobalNamespace::OnTilePostProcessPass_PassData>, context: crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext);
            ctor fn New(postProcessData: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn Setup(onTileUberMaterial: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>);
            inst fn SetupDithering(onTileUberMaterial: __il::Gc<crate::UnityEngine::Material>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>);
            inst fn SetupGrain(onTileUberMaterial: __il::Gc<crate::UnityEngine::Material>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, filmgrain: __il::Gc<crate::UnityEngine::Rendering::Universal::FilmGrain>, data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>);
            inst fn SetupLut(material: __il::Gc<crate::UnityEngine::Material>, colorLookup: __il::Gc<crate::UnityEngine::Rendering::Universal::ColorLookup>, colorAdjustments: __il::Gc<crate::UnityEngine::Rendering::Universal::ColorAdjustments>, lutSize: i32);
            inst fn SetupTonemapping(onTileUberMaterial: __il::Gc<crate::UnityEngine::Material>, tonemapping: __il::Gc<crate::UnityEngine::Rendering::Universal::Tonemapping>, isHdrGrading: bool);
            inst fn SetupVignette(material: __il::Gc<crate::UnityEngine::Material>, xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, width: i32, height: i32, vignette: __il::Gc<crate::UnityEngine::Rendering::Universal::Vignette>);
            inst fn TryGetCachedUserLutTextureHandle(colorLookup: __il::Gc<crate::UnityEngine::Rendering::Universal::ColorLookup>, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn _ctor(postProcessData: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OnTilePostProcessPass+PassData")]
cordl_type! {
    #[il2cpp("", "OnTilePostProcessPass/PassData", feature = "OnTilePostProcessPass+PassData")]
    class OnTilePostProcessPass_PassData: __il::Il2CppObject {
        fields {
            pub source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub lutTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub userLutTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub shaderPass: crate::GlobalNamespace::OnTilePostProcessPass_UberShaderPasses,
            pub scaleBias: crate::UnityEngine::Vector4,
            pub useXRVisibilityMesh: bool,
            pub xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>,
            pub msaaSamples: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OnTilePostProcessPass+ShaderConstants")]
cordl_type! {
    #[il2cpp("", "OnTilePostProcessPass/ShaderConstants", feature = "OnTilePostProcessPass+ShaderConstants")]
    class OnTilePostProcessPass_ShaderConstants: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OnTilePostProcessPass+UberShaderPasses")]
cordl_type! {
    #[il2cpp("", "OnTilePostProcessPass/UberShaderPasses")]
    enum OnTilePostProcessPass_UberShaderPasses: i32 {
        MSAASoftwareResolve = 1i32,
        MSAASoftwareResolveVisMesh = 4i32,
        Normal = 0i32,
        NormalVisMesh = 3i32,
        TextureRead = 2i32,
        TextureReadVisMesh = 5i32,
    }
}
