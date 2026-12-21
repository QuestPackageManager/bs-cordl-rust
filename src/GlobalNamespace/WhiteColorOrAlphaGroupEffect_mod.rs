use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_WhiteColorOrAlphaGroupEffect")]
cordl_type! {
    #[il2cpp("", "WhiteColorOrAlphaGroupEffect", feature = "WhiteColorOrAlphaGroupEffect")]
    class WhiteColorOrAlphaGroupEffect: crate::GlobalNamespace::LightColorGroupEffect, fields_at = 0xa4 {
        fields {
            pub _defaultColor: crate::UnityEngine::Color,
        }
        methods {
            virtual(4) fn GetColor(colorType: crate::GlobalNamespace::EnvironmentColorType, colorBoost: bool, brightness: f32) -> crate::UnityEngine::Color;
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::LightColorGroupEffect_InitData>, defaultColor: crate::UnityEngine::Color, lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::LightColorGroupEffect_InitData>, defaultColor: crate::UnityEngine::Color, lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>) = ".ctor";
        }
    }
}
