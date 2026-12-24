use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloorAdjustViewController")]
cordl_type! {
    #[il2cpp("", "FloorAdjustViewController", feature = "FloorAdjustViewController")]
    class FloorAdjustViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _yIncButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _yDecButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _playerHeightText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _settingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>,
            pub _playerHeight: f32,
        }
        consts {
            kMaxPlayerHeight: f32 = 3f32;
            kMinPlayerHeight: f32 = 0.5f32;
            kMoveStep: f32 = 0.05f32;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn Update();
            inst fn _DidActivate_b__10_0() = "<DidActivate>b__10_0";
            inst fn _DidActivate_b__10_1() = "<DidActivate>b__10_1";
            inst fn _ctor() = ".ctor";
        }
    }
}
