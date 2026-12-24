use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerHeightSettingsController")]
cordl_type! {
    #[il2cpp("", "PlayerHeightSettingsController", feature = "PlayerHeightSettingsController")]
    class PlayerHeightSettingsController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _setButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub valueDidChangeEvent: __il::Gc<crate::System::Action_1<f32>>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _value: f32,
        }
        methods {
            inst fn AutoSetHeight();
            inst fn Awake();
            inst fn Init(playerHeight: f32);
            ctor fn New();
            inst fn RefreshUI();
            inst fn _ctor() = ".ctor";
            inst fn add_valueDidChangeEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn get_value() -> f32;
            inst fn remove_valueDidChangeEvent(value: __il::Gc<crate::System::Action_1<f32>>);
        }
    }
}
