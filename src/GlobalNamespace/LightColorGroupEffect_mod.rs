use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightColorGroupEffect")]
cordl_type! {
    #[il2cpp("", "LightColorGroupEffect", feature = "LightColorGroupEffect")]
    class LightColorGroupEffect: __il::Il2CppObject {
        fields {
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _lightId: i32,
            pub _lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>,
            pub _tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>,
            pub _floatTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _lightColorBeatmapEventCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _fromColor: crate::UnityEngine::Color,
            pub _toColor: crate::UnityEngine::Color,
            pub _alternativeFromColor: crate::UnityEngine::Color,
            pub _alternativeToColor: crate::UnityEngine::Color,
            pub _fromStrobeFrequency: f32,
            pub _toStrobeFrequency: f32,
            pub _fromStrobeBrightness: f32,
            pub _toStrobeBrightness: f32,
            pub _strobeFade: bool,
            pub _usingBoostColors: bool,
        }
        types {
            #[cfg(feature = "LightColorGroupEffect+InitData")]
            pub InitData = crate::GlobalNamespace::LightColorGroupEffect_InitData;
        }
        methods {
            inst fn Cleanup();
            virtual(4) fn GetColor(colorType: crate::GlobalNamespace::EnvironmentColorType, colorBoost: bool, brightness: f32) -> crate::UnityEngine::Color;
            inst fn HandleColorChangeBeatmapEvent(currentEventData: __il::Gc<crate::GlobalNamespace::LightColorBeatmapEventData>);
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::LightColorGroupEffect_InitData>, lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>);
            inst fn SetColor(t: f32);
            inst fn SetData(fromColor: crate::UnityEngine::Color, toColor: crate::UnityEngine::Color, alternativeFromColor: crate::UnityEngine::Color, alternativeToColor: crate::UnityEngine::Color, fromStrobeBeatFrequency: f32, toStrobeBeatFrequency: f32, fromStrobeBrightness: f32, toStrobeBrightness: f32, strobeFade: bool);
            inst fn UseBoostColors(useBoostColors: bool);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::LightColorGroupEffect_InitData>, lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LightColorGroupEffect+InitData")]
cordl_type! {
    #[il2cpp("", "LightColorGroupEffect/InitData", feature = "LightColorGroupEffect+InitData")]
    class LightColorGroupEffect_InitData: __il::Il2CppObject {
        fields {
            pub groupId: i32,
            pub elementId: i32,
            pub lightId: i32,
        }
        methods {
            ctor fn New(groupId: i32, elementId: i32, lightId: i32);
            inst fn _ctor(groupId: i32, elementId: i32, lightId: i32) = ".ctor";
        }
    }
}
