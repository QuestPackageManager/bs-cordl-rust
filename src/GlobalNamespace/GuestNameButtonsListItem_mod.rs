use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GuestNameButtonsListItem")]
cordl_type! {
    #[il2cpp("", "GuestNameButtonsListItem", feature = "GuestNameButtonsListItem")]
    class GuestNameButtonsListItem: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _nameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _button: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _buttonPressed: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _Awake_b__7_0() = "<Awake>b__7_0";
            inst fn _ctor() = ".ctor";
            inst fn set_buttonPressed(value: __il::Gc<crate::System::Action>);
            inst fn set_nameText(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
