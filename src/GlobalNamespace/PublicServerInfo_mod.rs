use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PublicServerInfo")]
cordl_type! {
    #[il2cpp("", "PublicServerInfo", feature = "PublicServerInfo")]
    struct PublicServerInfo {
        fields {
            pub code: __il::Gc<__il::Il2CppString>,
            pub currentPlayerCount: i32,
        }
        methods {
            static fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::PublicServerInfo;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor(code: __il::Gc<__il::Il2CppString>, currentPlayerCount: i32) = ".ctor";
        }
    }
}
