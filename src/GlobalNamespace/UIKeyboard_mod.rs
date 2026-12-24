use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UIKeyboard")]
cordl_type! {
    #[il2cpp("", "UIKeyboard", feature = "UIKeyboard")]
    class UIKeyboard: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _keyButtonPrefab: __il::Gc<crate::GlobalNamespace::TextMeshProButton>,
            pub textKeyWasPressedEvent: __il::Gc<crate::System::Action_1<__il::Il2CppChar>>,
            pub deleteButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub okButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub cancelButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub _okButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _cancelButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _okButtonInteractivity: bool,
            pub _hideCancelButton: bool,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _Awake_b__21_0() = "<Awake>b__21_0";
            inst fn _Awake_b__21_1() = "<Awake>b__21_1";
            inst fn _Awake_b__21_2() = "<Awake>b__21_2";
            inst fn _Awake_b__21_3() = "<Awake>b__21_3";
            inst fn _ctor() = ".ctor";
            inst fn add_cancelButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_deleteButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_okButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_textKeyWasPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Il2CppChar>>);
            inst fn remove_cancelButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_deleteButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_okButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_textKeyWasPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Il2CppChar>>);
            inst fn set_enableOkButtonInteractivity(value: bool);
            inst fn set_hideCancelButton(value: bool);
        }
    }
}
