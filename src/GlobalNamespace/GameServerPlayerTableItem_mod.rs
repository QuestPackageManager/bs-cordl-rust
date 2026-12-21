use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServerPlayerTableItem")]
cordl_type! {
    #[il2cpp("", "GameServerPlayerTableItem", feature = "GameServerPlayerTableItem")]
    class GameServerPlayerTableItem: __il::Il2CppObject {
        fields {
            pub playerName: __il::Gc<__il::Il2CppString>,
            pub suggestedLevel: __il::Gc<__il::Il2CppString>,
            pub suggestedModifiers: __il::Gc<__il::Il2CppString>,
            pub isReady: bool,
        }
        methods {
            ctor fn New(playerName: __il::Gc<__il::Il2CppString>, suggestedLevel: __il::Gc<__il::Il2CppString>, suggestedModifiers: __il::Gc<__il::Il2CppString>, isReady: bool);
            inst fn _ctor(playerName: __il::Gc<__il::Il2CppString>, suggestedLevel: __il::Gc<__il::Il2CppString>, suggestedModifiers: __il::Gc<__il::Il2CppString>, isReady: bool) = ".ctor";
        }
    }
}
