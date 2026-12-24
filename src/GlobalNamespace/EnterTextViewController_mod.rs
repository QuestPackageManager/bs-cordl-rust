use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnterTextViewController")]
cordl_type! {
    #[il2cpp("", "EnterTextViewController", feature = "EnterTextViewController")]
    class EnterTextViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _textEntryController: __il::Gc<crate::GlobalNamespace::VRTextEntryController>,
            pub _titleText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _okButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::EnterTextViewController>, __il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn Init(titleText: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn OkButtonPressed();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::EnterTextViewController>, __il::Gc<__il::Il2CppString>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::EnterTextViewController>, __il::Gc<__il::Il2CppString>>>);
        }
    }
}
