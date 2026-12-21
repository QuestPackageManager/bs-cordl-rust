use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectMultiplayerLobbyDestination")]
cordl_type! {
    #[il2cpp("", "SelectMultiplayerLobbyDestination", feature = "SelectMultiplayerLobbyDestination")]
    class SelectMultiplayerLobbyDestination: crate::GlobalNamespace::MenuDestination {
        fields {
            pub lobbySecret: __il::Gc<__il::Il2CppString>,
            pub lobbyCode: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_Il2CppString0(lobbySecret: __il::Gc<__il::Il2CppString>, lobbyCode: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString1(lobbyCode: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppString0(lobbySecret: __il::Gc<__il::Il2CppString>, lobbyCode: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString1(lobbyCode: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
