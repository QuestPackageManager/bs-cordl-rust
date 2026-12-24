use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassEffectSO")]
cordl_type! {
    #[il2cpp("", "BloomPrePassEffectSO", feature = "BloomPrePassEffectSO")]
    class BloomPrePassEffectSO: crate::GlobalNamespace::TextureEffectSO, contract = BloomPrePassEffectSO_Methods, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IBloomPrePassParams,
        }
        fields {
            pub _textureWidth: i32,
            pub _textureHeight: i32,
            pub _fov: crate::UnityEngine::Vector2,
            pub _linesWidth: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_fov() -> crate::UnityEngine::Vector2;
            inst fn get_linesWidth() -> f32;
            inst fn get_textureEffect() -> __il::Gc<crate::GlobalNamespace::TextureEffectSO>;
            inst fn get_textureHeight() -> i32;
            inst fn get_textureWidth() -> i32;
            virtual(13) fn get_toneMapping() -> crate::GlobalNamespace::ToneMapping;
        }
    }
}
