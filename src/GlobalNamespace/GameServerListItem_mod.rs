use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServerListItem")]
cordl_type! {
    #[il2cpp("", "GameServerListItem", feature = "GameServerListItem")]
    class GameServerListItem: __il::Il2CppObject {
        fields {
            pub serverName: __il::Gc<__il::Il2CppString>,
            pub capacity: i32,
            pub occupied: i32,
            pub password: bool,
        }
        methods {
            ctor fn New(serverName: __il::Gc<__il::Il2CppString>, capacity: i32, occupied: i32, password: bool);
            inst fn _ctor(serverName: __il::Gc<__il::Il2CppString>, capacity: i32, occupied: i32, password: bool) = ".ctor";
        }
    }
}
