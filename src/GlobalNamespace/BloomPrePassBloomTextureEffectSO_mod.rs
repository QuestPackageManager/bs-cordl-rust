use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBloomTextureEffectSO")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBloomTextureEffectSO", feature = "BloomPrePassBloomTextureEffectSO")]
    class BloomPrePassBloomTextureEffectSO: crate::GlobalNamespace::BloomPrePassEffectSO, fields_at = 0x2c {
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
            ctor fn New();
            virtual(5) fn Render(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_toneMapping() -> crate::GlobalNamespace::ToneMapping;
        }
    }
}
