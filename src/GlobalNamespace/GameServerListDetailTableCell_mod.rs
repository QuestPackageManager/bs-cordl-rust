use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServerListDetailTableCell")]
cordl_type! {
    #[il2cpp("", "GameServerListDetailTableCell", feature = "GameServerListDetailTableCell")]
    class GameServerListDetailTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _joinServerButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub joinServerButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
        }
        methods {
            ctor fn New();
            virtual(6) fn Start();
            inst fn _Start_b__5_0() = "<Start>b__5_0";
            inst fn _ctor() = ".ctor";
            inst fn add_joinServerButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_joinServerButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
