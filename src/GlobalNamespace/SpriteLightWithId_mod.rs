use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SpriteLightWithId")]
cordl_type! {
    #[il2cpp("", "SpriteLightWithId", feature = "SpriteLightWithId")]
    class SpriteLightWithId: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _spriteRenderer: __il::Gc<crate::UnityEngine::SpriteRenderer>,
            pub _hideIfAlphaOutOfRange: bool,
            pub _hideAlphaRangeMin: f32,
            pub _hideAlphaRangeMax: f32,
            pub _intensity: f32,
            pub _minAlpha: f32,
            pub _multiplyColorByAlpha: crate::GlobalNamespace::SpriteLightWithId_MultiplyColorByAlphaType,
            pub _setColorOnly: bool,
            pub _setAlphaOnly: bool,
            pub _setOnlyOnce: bool,
        }
        types {
            #[cfg(feature = "SpriteLightWithId+MultiplyColorByAlphaType")]
            pub MultiplyColorByAlphaType = crate::GlobalNamespace::SpriteLightWithId_MultiplyColorByAlphaType;
        }
        methods {
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
#[cfg(feature = "cordl_class_SpriteLightWithId+MultiplyColorByAlphaType")]
cordl_type! {
    #[il2cpp("", "SpriteLightWithId/MultiplyColorByAlphaType")]
    enum SpriteLightWithId_MultiplyColorByAlphaType: i32 {
        AfterApplyingMinAlpha = 2i32,
        BeforeApplyingMinAlpha = 1i32,
        None = 0i32,
    }
}
