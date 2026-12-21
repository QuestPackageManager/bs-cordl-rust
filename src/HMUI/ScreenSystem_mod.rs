use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ScreenSystem")]
cordl_type! {
    #[il2cpp("HMUI", "ScreenSystem", feature = "HMUI+ScreenSystem")]
    class ScreenSystem: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _mainScreen: __il::Gc<crate::HMUI::Screen>,
            pub _leftScreen: __il::Gc<crate::HMUI::Screen>,
            pub _rightScreen: __il::Gc<crate::HMUI::Screen>,
            pub _bottomScreen: __il::Gc<crate::HMUI::Screen>,
            pub _topScreen: __il::Gc<crate::HMUI::Screen>,
            pub _backButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _titleViewController: __il::Gc<crate::HMUI::TitleViewController>,
            pub backButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub _backButtonIsVisible: bool,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetBackButton(visible: bool, animated: bool);
            inst fn _Awake_b__24_0() = "<Awake>b__24_0";
            inst fn _ctor() = ".ctor";
            inst fn add_backButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_bottomScreen() -> __il::Gc<crate::HMUI::Screen>;
            inst fn get_leftScreen() -> __il::Gc<crate::HMUI::Screen>;
            inst fn get_mainScreen() -> __il::Gc<crate::HMUI::Screen>;
            inst fn get_rightScreen() -> __il::Gc<crate::HMUI::Screen>;
            inst fn get_titleViewController() -> __il::Gc<crate::HMUI::TitleViewController>;
            inst fn get_topScreen() -> __il::Gc<crate::HMUI::Screen>;
            inst fn remove_backButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
