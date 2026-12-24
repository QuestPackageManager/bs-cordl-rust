use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HowToPlayViewController")]
cordl_type! {
    #[il2cpp("", "HowToPlayViewController", feature = "HowToPlayViewController")]
    class HowToPlayViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _tutorialButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _creditsButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::HowToPlayViewController_HowToPlayOptions>>,
        }
        types {
            #[cfg(feature = "HowToPlayViewController+HowToPlayOptions")]
            pub HowToPlayOptions = crate::GlobalNamespace::HowToPlayViewController_HowToPlayOptions;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _DidActivate_b__6_0() = "<DidActivate>b__6_0";
            inst fn _DidActivate_b__6_1() = "<DidActivate>b__6_1";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::HowToPlayViewController_HowToPlayOptions>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::HowToPlayViewController_HowToPlayOptions>>);
        }
    }
}
#[cfg(feature = "cordl_class_HowToPlayViewController+HowToPlayOptions")]
cordl_type! {
    #[il2cpp("", "HowToPlayViewController/HowToPlayOptions")]
    enum HowToPlayViewController_HowToPlayOptions: i32 {
        Credits = 1i32,
        HowToPlay = 0i32,
    }
}
