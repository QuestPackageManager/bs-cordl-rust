use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBloomPrePassParams")]
cordl_type! {
    #[il2cpp("", "IBloomPrePassParams", feature = "IBloomPrePassParams")]
    interface IBloomPrePassParams, contract = IBloomPrePassParams_Methods {
        methods {
            virtual(3) fn get_fov() -> crate::UnityEngine::Vector2;
            virtual(4) fn get_linesWidth() -> f32;
            virtual(0) fn get_textureEffect() -> __il::Gc<crate::GlobalNamespace::TextureEffectSO>;
            virtual(2) fn get_textureHeight() -> i32;
            virtual(1) fn get_textureWidth() -> i32;
            virtual(5) fn get_toneMapping() -> crate::GlobalNamespace::ToneMapping;
        }
    }
}
