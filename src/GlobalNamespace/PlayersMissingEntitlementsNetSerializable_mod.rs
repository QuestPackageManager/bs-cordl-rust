use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayersMissingEntitlementsNetSerializable")]
cordl_type! {
    #[il2cpp("", "PlayersMissingEntitlementsNetSerializable", feature = "PlayersMissingEntitlementsNetSerializable")]
    class PlayersMissingEntitlementsNetSerializable: crate::GlobalNamespace::PoolableSerializable {
        fields {
            pub _playersWithoutEntitlements: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(11) fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(playersWithoutEntitlements: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>;
            ctor fn New();
            static fn Obtain() -> __il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>;
            virtual(10) fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            inst fn get_playersWithoutEntitlements() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
