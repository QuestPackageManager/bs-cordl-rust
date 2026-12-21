use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BufferedLightColorGroupEffect")]
cordl_type! {
    #[il2cpp("", "BufferedLightColorGroupEffect", feature = "BufferedLightColorGroupEffect")]
    class BufferedLightColorGroupEffect: __il::Il2CppObject {
        fields {
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _colorBoostBeatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _lightColorBeatmapEventCallbackWrappers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>>>,
            pub _lastIndex: i32,
            pub _timesBuffer: __il::Gc<__il::Il2CppArray<f32>>,
            pub _colorsBuffer: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _elementIdsBuffer: __il::Gc<__il::Il2CppArray<f32>>,
            pub _useBoostColors: bool,
            pub _didReceiveEventThisFrame: bool,
        }
        consts {
            kBufferSize: i32 = 24i32;
        }
        types {
            #[cfg(feature = "BufferedLightColorGroupEffect+InitData")]
            pub InitData = crate::GlobalNamespace::BufferedLightColorGroupEffect_InitData;
        }
        methods {
            inst fn Cleanup();
            virtual(4) fn GetColor(colorType: crate::GlobalNamespace::EnvironmentColorType, colorBoost: bool, brightness: f32) -> crate::UnityEngine::Color;
            inst fn HandleBeatmapCallbacksControllerDidProcessAllCallbacksThisFrame();
            inst fn HandleColorBoostBeatmapEvent(colorBoost: __il::Gc<crate::GlobalNamespace::ColorBoostBeatmapEventData>);
            inst fn HandleColorChangeBeatmapEvent(currentEvent: __il::Gc<crate::GlobalNamespace::LightColorBeatmapEventData>);
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::BufferedLightColorGroupEffect_InitData>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::BufferedLightColorGroupEffect_InitData>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BufferedLightColorGroupEffect+InitData")]
cordl_type! {
    #[il2cpp("", "BufferedLightColorGroupEffect/InitData", feature = "BufferedLightColorGroupEffect+InitData")]
    class BufferedLightColorGroupEffect_InitData: __il::Il2CppObject {
        fields {
            pub lightGroup: __il::Gc<crate::GlobalNamespace::LightGroup>,
            pub materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
        }
        methods {
            ctor fn New(lightGroup: __il::Gc<crate::GlobalNamespace::LightGroup>, materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>);
            inst fn _ctor(lightGroup: __il::Gc<crate::GlobalNamespace::LightGroup>, materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>) = ".ctor";
        }
    }
}
