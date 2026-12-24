use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MenuLightsManager")]
cordl_type! {
    #[il2cpp("", "MenuLightsManager", feature = "MenuLightsManager")]
    class MenuLightsManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _defaultPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _preset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _originalColors: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, crate::UnityEngine::Color>>,
            pub _animationTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _alphaMultiplier: f32,
        }
        consts {
            kDefaultAnimationDuration: f32 = 0.5f32;
        }
        methods {
            inst fn ApplyTargetColors(animated: bool, duration: f32);
            inst fn CurrentColorForID(lightId: i32) -> crate::UnityEngine::Color;
            inst fn GetLightsCount() -> i32;
            inst fn GetTarget(lightIdColorPair: __il::Gc<crate::GlobalNamespace::LightIdColorPair>) -> crate::System::ValueTuple_2<i32, crate::UnityEngine::Color>;
            inst fn GetTargetForIndex(index: i32) -> crate::System::ValueTuple_2<i32, crate::UnityEngine::Color>;
            inst fn HandleTweenFinished();
            ctor fn New();
            inst fn RefreshColors();
            inst fn ResetColorPresetToDefault(animated: bool);
            inst fn SaveOriginalColors();
            inst fn SetAlphaMultiplier(alphaMultiplier: f32, animated: bool, duration: f32);
            inst fn SetColor(lightId: i32, color: crate::UnityEngine::Color);
            inst fn SetColorPreset(preset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>, animated: bool, duration: f32);
            inst fn SetDefaultPreset(preset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>, animated: bool);
            inst fn SetTargetColors();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn StartLightAnimation(duration: f32);
            inst fn UpdateColors(interpolationFactor: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
