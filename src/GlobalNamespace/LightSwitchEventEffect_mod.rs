use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightSwitchEventEffect")]
cordl_type! {
    #[il2cpp("", "LightSwitchEventEffect", feature = "LightSwitchEventEffect")]
    class LightSwitchEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lightColor0: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _lightColor1: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _highlightColor0: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _highlightColor1: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _lightColor0Boost: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _lightColor1Boost: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _highlightColor0Boost: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _highlightColor1Boost: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _offColorIntensity: f32,
            pub _lightOnStart: bool,
            pub _lightsID: i32,
            pub _event: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _colorTween: __il::Gc<crate::Tweening::ColorTween>,
            pub _alternativeFromColor: crate::UnityEngine::Color,
            pub _alternativeToColor: crate::UnityEngine::Color,
            pub _usingBoostColors: bool,
            pub _colorChangeBeatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _colorBoostBeatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        consts {
            kFlashAndFadeDuration: f32 = 1.5f32;
            kHighlightDuration: f32 = 0.6f32;
        }
        methods {
            inst fn ApplyDefaultColor();
            inst fn CheckNextEventForFade(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            inst fn GetDefaultColors() -> crate::System::ValueTuple_2<crate::UnityEngine::Color, crate::UnityEngine::Color>;
            inst fn GetHighlightColor(beatmapEventValue: i32, colorBoost: bool) -> crate::UnityEngine::Color;
            inst fn GetNormalColor(beatmapEventValue: i32, colorBoost: bool) -> crate::UnityEngine::Color;
            inst fn HandleColorBoostBeatmapEvent(eventData: __il::Gc<crate::GlobalNamespace::ColorBoostBeatmapEventData>);
            inst fn HandleColorChangeBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetColor(color: crate::UnityEngine::Color);
            inst fn SetupTweenAndSaveOtherColors(fromColor: crate::UnityEngine::Color, toColor: crate::UnityEngine::Color, alternativeFromColor: crate::UnityEngine::Color, alternativeToColor: crate::UnityEngine::Color);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_eventType() -> crate::GlobalNamespace::BasicBeatmapEventType;
            inst fn get_lightsId() -> i32;
        }
    }
}
