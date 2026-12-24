use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SoloModeSelectionViewController")]
cordl_type! {
    #[il2cpp("", "SoloModeSelectionViewController", feature = "SoloModeSelectionViewController")]
    class SoloModeSelectionViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _freePlayModeButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _oneSaberModeButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _noArrowsModeButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _dismissButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SoloModeSelectionViewController>, crate::GlobalNamespace::SoloModeSelectionViewController_MenuType>>,
        }
        types {
            #[cfg(feature = "SoloModeSelectionViewController+MenuType")]
            pub MenuType = crate::GlobalNamespace::SoloModeSelectionViewController_MenuType;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn HandleMenuButton(subMenuType: crate::GlobalNamespace::SoloModeSelectionViewController_MenuType);
            ctor fn New();
            inst fn _DidActivate_b__8_0() = "<DidActivate>b__8_0";
            inst fn _DidActivate_b__8_1() = "<DidActivate>b__8_1";
            inst fn _DidActivate_b__8_2() = "<DidActivate>b__8_2";
            inst fn _DidActivate_b__8_3() = "<DidActivate>b__8_3";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SoloModeSelectionViewController>, crate::GlobalNamespace::SoloModeSelectionViewController_MenuType>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SoloModeSelectionViewController>, crate::GlobalNamespace::SoloModeSelectionViewController_MenuType>>);
        }
    }
}
#[cfg(feature = "cordl_class_SoloModeSelectionViewController+MenuType")]
cordl_type! {
    #[il2cpp("", "SoloModeSelectionViewController/MenuType")]
    enum SoloModeSelectionViewController_MenuType: i32 {
        Back = 3i32,
        FreePlayMode = 0i32,
        NoArrowsMode = 1i32,
        OneSaberMode = 2i32,
    }
}
