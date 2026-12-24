use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SimpleDialogPromptViewController")]
cordl_type! {
    #[il2cpp("", "SimpleDialogPromptViewController", feature = "SimpleDialogPromptViewController")]
    class SimpleDialogPromptViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _titleText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _messageText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _buttons: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Button>>>,
            pub _buttonTexts: __il::Gc<__il::Il2CppArray<__il::Gc<crate::TMPro::TextMeshProUGUI>>>,
            pub _didFinishAction: __il::Gc<crate::System::Action_1<i32>>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn Init_Action_1_0(title: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, buttonText: __il::Gc<__il::Il2CppString>, didFinishAction: __il::Gc<crate::System::Action_1<i32>>) = "Init";
            inst fn Init_Il2CppString_Action_1_1(title: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, firstButtonText: __il::Gc<__il::Il2CppString>, secondButtonText: __il::Gc<__il::Il2CppString>, didFinishAction: __il::Gc<crate::System::Action_1<i32>>) = "Init";
            inst fn Init_Il2CppString_Il2CppString_Action_1_2(title: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, firstButtonText: __il::Gc<__il::Il2CppString>, secondButtonText: __il::Gc<__il::Il2CppString>, thirdButtonText: __il::Gc<__il::Il2CppString>, didFinishAction: __il::Gc<crate::System::Action_1<i32>>) = "Init";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
