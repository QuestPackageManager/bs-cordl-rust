use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DropdownDialogPromptViewController")]
cordl_type! {
    #[il2cpp("", "DropdownDialogPromptViewController", feature = "DropdownDialogPromptViewController")]
    class DropdownDialogPromptViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _titleText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _messageText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _dropdownLabel: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _dropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub _buttons: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DropdownDialogPromptViewController_ButtonAndLabel>>>,
            pub _didFinishAction: __il::Gc<crate::System::Action_1<crate::System::ValueTuple_2<i32, i32>>>,
            pub _dropdownValues: __il::Gc<__il::Il2CppArray<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, i32>>>,
        }
        types {
            #[cfg(feature = "DropdownDialogPromptViewController+ButtonAndLabel")]
            pub ButtonAndLabel = crate::GlobalNamespace::DropdownDialogPromptViewController_ButtonAndLabel;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn Init(title: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, dropdownLabel: __il::Gc<__il::Il2CppString>, dropdownValues: __il::Gc<__il::Il2CppArray<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, i32>>>, didFinishAction: __il::Gc<crate::System::Action_1<crate::System::ValueTuple_2<i32, i32>>>, buttonTexts: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            ctor fn New();
            inst fn OnButtonClick(buttonNum: i32);
            inst fn _ctor() = ".ctor";
            inst fn add__didFinishAction(value: __il::Gc<crate::System::Action_1<crate::System::ValueTuple_2<i32, i32>>>);
            inst fn get_selectedValue() -> i32;
            inst fn remove__didFinishAction(value: __il::Gc<crate::System::Action_1<crate::System::ValueTuple_2<i32, i32>>>);
        }
    }
}
#[cfg(feature = "cordl_class_DropdownDialogPromptViewController+ButtonAndLabel")]
cordl_type! {
    #[il2cpp("", "DropdownDialogPromptViewController/ButtonAndLabel", feature = "DropdownDialogPromptViewController+ButtonAndLabel")]
    class DropdownDialogPromptViewController_ButtonAndLabel: __il::Il2CppObject {
        fields {
            pub _component: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _label: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_component() -> __il::Gc<crate::UnityEngine::UI::Button>;
            inst fn get_label() -> __il::Gc<crate::TMPro::TextMeshProUGUI>;
        }
    }
}
