use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SpriteArrayLightWithId")]
cordl_type! {
    #[il2cpp("", "SpriteArrayLightWithId", feature = "SpriteArrayLightWithId")]
    class SpriteArrayLightWithId: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _spriteRenderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::SpriteRenderer>>>,
            pub _hideIfAlphaOutOfRange: bool,
            pub _hideAlphaRangeMin: f32,
            pub _hideAlphaRangeMax: f32,
            pub _intensity: f32,
            pub _minAlpha: f32,
            pub _multiplyColorByAlpha: crate::GlobalNamespace::SpriteArrayLightWithId_MultiplyColorByAlphaType,
            pub _setColorOnly: bool,
            pub _setAlphaOnly: bool,
            pub _setOnlyOnce: bool,
        }
        types {
            #[cfg(feature = "SpriteArrayLightWithId+MultiplyColorByAlphaType")]
            pub MultiplyColorByAlphaType = crate::GlobalNamespace::SpriteArrayLightWithId_MultiplyColorByAlphaType;
        }
        methods {
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
#[cfg(feature = "cordl_class_SpriteArrayLightWithId+MultiplyColorByAlphaType")]
cordl_type! {
    #[il2cpp("", "SpriteArrayLightWithId/MultiplyColorByAlphaType")]
    enum SpriteArrayLightWithId_MultiplyColorByAlphaType: i32 {
        AfterApplyingMinAlpha = 2i32,
        BeforeApplyingMinAlpha = 1i32,
        None = 0i32,
    }
}
