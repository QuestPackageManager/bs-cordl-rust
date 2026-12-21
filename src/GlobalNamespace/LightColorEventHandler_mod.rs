use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightColorEventHandler")]
cordl_type! {
    #[il2cpp("", "LightColorEventHandler", feature = "LightColorEventHandler")]
    class LightColorEventHandler: __il::Il2CppObject {
        fields {
            pub _lightId: i32,
            pub _groupId: i32,
            pub _elementId: i32,
            pub _lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>,
            pub _tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>,
            pub _getColor: __il::Gc<crate::GlobalNamespace::LightColorEventHandler_GetColorDelegate>,
            pub _floatTween: __il::Gc<crate::Tweening::FloatTween>,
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
            #[cfg(feature = "LightColorEventHandler+GetColorDelegate")]
            pub GetColorDelegate = crate::GlobalNamespace::LightColorEventHandler_GetColorDelegate;
            #[cfg(feature = "LightColorEventHandler+InitData")]
            pub InitData = crate::GlobalNamespace::LightColorEventHandler_InitData;
        }
        methods {
            inst fn Cleanup();
            inst fn HandleColorEvent(currentEventData: __il::Gc<crate::GlobalNamespace::LightColorBeatmapEventData>);
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::LightColorEventHandler_InitData>);
            inst fn SetColor(t: f32);
            inst fn SetData(fromColor: crate::UnityEngine::Color, toColor: crate::UnityEngine::Color, alternativeFromColor: crate::UnityEngine::Color, alternativeToColor: crate::UnityEngine::Color, fromStrobeBeatFrequency: f32, toStrobeBeatFrequency: f32, fromStrobeBrightness: f32, toStrobeBrightness: f32, strobeFade: bool);
            inst fn UseBoostColors(useBoostColors: bool);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::LightColorEventHandler_InitData>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LightColorEventHandler+GetColorDelegate")]
cordl_type! {
    #[il2cpp("", "LightColorEventHandler/GetColorDelegate", feature = "LightColorEventHandler+GetColorDelegate")]
    class LightColorEventHandler_GetColorDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(colorType: crate::GlobalNamespace::EnvironmentColorType, colorBoost: bool, brightness: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::UnityEngine::Color;
            virtual(13) fn Invoke(colorType: crate::GlobalNamespace::EnvironmentColorType, colorBoost: bool, brightness: f32) -> crate::UnityEngine::Color;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LightColorEventHandler+InitData")]
cordl_type! {
    #[il2cpp("", "LightColorEventHandler/InitData", feature = "LightColorEventHandler+InitData")]
    class LightColorEventHandler_InitData: __il::Il2CppObject {
        fields {
            pub lightId: i32,
            pub groupId: i32,
            pub elementId: i32,
            pub lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>,
            pub tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>,
            pub getColor: __il::Gc<crate::GlobalNamespace::LightColorEventHandler_GetColorDelegate>,
        }
        methods {
            ctor fn New_LightWithIdManager_SongTimeTweeningManager_ColorManager_IBpmController_LightColorEventHandler_GetColorDelegate0(lightId: i32, lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>, bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>, getColor: __il::Gc<crate::GlobalNamespace::LightColorEventHandler_GetColorDelegate>);
            ctor fn New_i32_LightWithIdManager_SongTimeTweeningManager_ColorManager_IBpmController_LightColorEventHandler_GetColorDelegate1(groupId: i32, elementId: i32, lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>, bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>, getColor: __il::Gc<crate::GlobalNamespace::LightColorEventHandler_GetColorDelegate>);
            inst fn _ctor_LightWithIdManager_SongTimeTweeningManager_ColorManager_IBpmController_LightColorEventHandler_GetColorDelegate0(lightId: i32, lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>, bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>, getColor: __il::Gc<crate::GlobalNamespace::LightColorEventHandler_GetColorDelegate>) = ".ctor";
            inst fn _ctor_i32_LightWithIdManager_SongTimeTweeningManager_ColorManager_IBpmController_LightColorEventHandler_GetColorDelegate1(groupId: i32, elementId: i32, lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>, bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>, getColor: __il::Gc<crate::GlobalNamespace::LightColorEventHandler_GetColorDelegate>) = ".ctor";
        }
    }
}
