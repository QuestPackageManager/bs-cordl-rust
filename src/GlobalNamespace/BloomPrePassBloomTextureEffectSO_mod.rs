use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBloomTextureEffectSO")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBloomTextureEffectSO", feature = "BloomPrePassBloomTextureEffectSO")]
    class BloomPrePassBloomTextureEffectSO: crate::GlobalNamespace::BloomPrePassEffectSO, fields_at = 0x2c, marker = UnityObject {
        fields {
            pub _radius: f32,
            pub _intensity: f32,
            pub _downBloomIntensityOffset: f32,
            pub _uniformPyramidWeights: bool,
            pub _pyramidWeightsParam: f32,
            pub _firstUpsampleBrightness: f32,
            pub _finalUpsampleBrightness: f32,
            pub _prefilterPass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass,
            pub _downsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass,
            pub _upsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass,
            pub _finalUpsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass,
            pub _bloomRenderer: __il::Gc<crate::GlobalNamespace::PyramidBloomRendererSO>,
            pub _bloomFog: __il::Gc<crate::GlobalNamespace::BloomFogSO>,
        }
        methods {
            virtual(5) fn BindAndFetchTempTextureHandles(builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IUnsafeRenderGraphBuilder>, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, destDesc: crate::UnityEngine::RenderTextureDescriptor, textureHandles: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>);
            ctor fn New();
            virtual(6) fn Render(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, src: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, dest: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, tempTextures: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_toneMapping() -> crate::GlobalNamespace::ToneMapping;
        }
    }
}
