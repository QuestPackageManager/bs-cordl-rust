use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarSelectionView")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarSelectionView", feature = "BeatSaber+AvatarCore+AvatarSelectionView")]
    class AvatarSelectionView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _createButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _editButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _setAsPreferredButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _currentlyPreferredText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _backgroundImageView: __il::Gc<crate::HMUI::ImageView>,
            pub _preferredColor: crate::UnityEngine::Color,
            pub _normalColor: crate::UnityEngine::Color,
            pub didPressEditButtonEvent: __il::Gc<crate::System::Action>,
            pub didPressCreateButtonEvent: __il::Gc<crate::System::Action>,
            pub didPressPreferredButtonEvent: __il::Gc<crate::System::Action>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
        }
        methods {
            virtual(7) fn Activate();
            virtual(8) fn Deactivate();
            ctor fn New();
            virtual(6) fn SetCreated(isCreated: bool);
            virtual(5) fn SetPreferred(isPreferred: bool);
            virtual(4) fn Start();
            inst fn _Start_b__20_0() = "<Start>b__20_0";
            inst fn _Start_b__20_1() = "<Start>b__20_1";
            inst fn _Start_b__20_2() = "<Start>b__20_2";
            inst fn _ctor() = ".ctor";
            inst fn add_didPressCreateButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didPressEditButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didPressPreferredButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn remove_didPressCreateButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didPressEditButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didPressPreferredButtonEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
