use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerAvatarsData")]
cordl_type! {
    #[il2cpp("", "MultiplayerAvatarsData", feature = "MultiplayerAvatarsData")]
    struct MultiplayerAvatarsData {
        implements {
            crate::LiteNetLib::Utils::INetImmutableSerializable,
            crate::LiteNetLib::Utils::INetImmutableSerializable_1<crate::GlobalNamespace::MultiplayerAvatarsData>,
            crate::System::IEquatable_1<crate::GlobalNamespace::MultiplayerAvatarsData>,
        }
        fields {
            pub multiplayerAvatarsData: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::MultiplayerAvatarData>>,
            pub supportedAvatarTypeIdHashesBloomFilter: crate::GlobalNamespace::BitMask128,
        }
        methods {
            static fn CreateEmpty() -> crate::GlobalNamespace::MultiplayerAvatarsData;
            inst fn CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::MultiplayerAvatarsData;
            static fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::MultiplayerAvatarsData;
            static fn DeserializeAvatarsData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::MultiplayerAvatarData>>;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_MultiplayerAvatarsData0(other: crate::GlobalNamespace::MultiplayerAvatarsData) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn HasSameAvatars(other: crate::GlobalNamespace::MultiplayerAvatarsData) -> bool;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn SerializeAvatarsData(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn SupportsOptionalAvatarDataType(typeHash: u32) -> bool;
            inst fn _ctor_BitMask128_1(multiplayerAvatarsData: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::MultiplayerAvatarData>>, supportedAvatarTypeIdHashesBloomFilter: crate::GlobalNamespace::BitMask128) = ".ctor";
            inst fn _ctor_IEnumerable_1_0(multiplayerAvatarsData: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::MultiplayerAvatarData>>, supportedAvatarTypeIdHashes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<u32>>) = ".ctor";
            inst fn get_hasAvatars() -> bool;
        }
    }
}
