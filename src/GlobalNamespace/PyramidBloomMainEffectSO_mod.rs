use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PyramidBloomMainEffectSO")]
cordl_type! {
    #[il2cpp("", "PyramidBloomMainEffectSO", feature = "PyramidBloomMainEffectSO")]
    class PyramidBloomMainEffectSO: crate::GlobalNamespace::MainEffectSO, marker = UnityObject {
        fields {
            pub _bloomRenderer: __il::Gc<crate::GlobalNamespace::PyramidBloomRendererSO>,
            pub _bloomFog: __il::Gc<crate::GlobalNamespace::BloomFogSO>,
            pub _fadeShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _mainEffectShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _bloomBlendFactor: f32,
            pub _bloomRadius: f32,
            pub _bloomIntensity: f32,
            pub _downBloomIntensityOffset: f32,
            pub _pyramidWeightsParam: f32,
            pub _alphaWeights: f32,
            pub _preFilterPass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass,
            pub _downsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass,
            pub _upsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass,
            pub _finalUpsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass,
            pub _bloomTextureWidth: i32,
            pub _baseColorBoost: f32,
            pub _baseColorBoostThreshold: f32,
            pub _fadeMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _mainEffectMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            virtual(5) fn BindAndFetchTempTextureHandles(builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IUnsafeRenderGraphBuilder>, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, destDesc: crate::UnityEngine::RenderTextureDescriptor, textureHandles: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>);
            inst fn LazyInitializeMaterials();
            ctor fn New();
            inst fn OnDisable();
            virtual(4) fn OnEnable();
            virtual(8) fn PostRender(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, fade: f32);
            virtual(6) fn PreRender(cmd: __il::Gc<crate::UnityEngine::Rendering::IBaseCommandBuffer>);
            virtual(7) fn Render(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, src: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, bloomTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, dest: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, tempTextures: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>, fade: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_bloomTextureWidth() -> i32;
            virtual(9) fn get_hasPostProcessEffect() -> bool;
        }
    }
}
