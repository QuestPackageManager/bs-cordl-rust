use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Deeplink")]
cordl_type! {
    #[il2cpp("", "Deeplink", feature = "Deeplink")]
    class Deeplink: __il::Il2CppObject {
        fields {
            pub Destination: __il::Gc<__il::Il2CppString>,
            pub LevelID: __il::Gc<__il::Il2CppString>,
            pub PackID: __il::Gc<__il::Il2CppString>,
            pub Difficulty: __il::Gc<__il::Il2CppString>,
            pub Characteristic: __il::Gc<__il::Il2CppString>,
            pub MultiplayerLobbyCode: __il::Gc<__il::Il2CppString>,
            pub MultiplayerSecret: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn FromJson(jsonDeeplink: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::Deeplink>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
