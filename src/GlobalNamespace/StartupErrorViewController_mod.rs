use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StartupErrorViewController")]
cordl_type! {
    #[il2cpp("", "StartupErrorViewController", feature = "StartupErrorViewController")]
    class StartupErrorViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TMP_Text>,
            pub _quitButton: __il::Gc<crate::UnityEngine::UI::Button>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn HandleQuitButtonPressed();
            ctor fn New();
            inst fn SetMessage(message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
