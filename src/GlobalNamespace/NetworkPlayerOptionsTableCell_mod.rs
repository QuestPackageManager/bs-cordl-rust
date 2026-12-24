use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkPlayerOptionsTableCell")]
cordl_type! {
    #[il2cpp("", "NetworkPlayerOptionsTableCell", feature = "NetworkPlayerOptionsTableCell")]
    class NetworkPlayerOptionsTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _buttons: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Button>>>,
            pub _buttonTexts: __il::Gc<__il::Il2CppArray<__il::Gc<crate::TMPro::TextMeshProUGUI>>>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _player: __il::Gc<crate::GlobalNamespace::INetworkPlayer>,
        }
        methods {
            inst fn Block();
            inst fn Invite();
            inst fn Join();
            inst fn Kick();
            inst fn Leave();
            ctor fn New();
            inst fn Refresh();
            inst fn Unblock();
            inst fn _ctor() = ".ctor";
            inst fn get_player() -> __il::Gc<crate::GlobalNamespace::INetworkPlayer>;
            inst fn set_player(value: __il::Gc<crate::GlobalNamespace::INetworkPlayer>);
        }
    }
}
