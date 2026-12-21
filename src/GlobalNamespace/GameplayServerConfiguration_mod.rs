use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayServerConfiguration")]
cordl_type! {
    #[il2cpp("", "GameplayServerConfiguration", feature = "GameplayServerConfiguration")]
    struct GameplayServerConfiguration {
        implements {
            crate::LiteNetLib::Utils::INetImmutableSerializable,
            crate::LiteNetLib::Utils::INetImmutableSerializable_1<crate::GlobalNamespace::GameplayServerConfiguration>,
            crate::System::IEquatable_1<crate::GlobalNamespace::GameplayServerConfiguration>,
        }
        fields {
            pub maxPlayerCount: i32,
            pub discoveryPolicy: crate::GlobalNamespace::DiscoveryPolicy,
            pub invitePolicy: crate::GlobalNamespace::InvitePolicy,
            pub gameplayServerMode: crate::GlobalNamespace::GameplayServerMode,
            pub songSelectionMode: crate::GlobalNamespace::SongSelectionMode,
            pub gameplayServerControlSettings: crate::GlobalNamespace::GameplayServerControlSettings,
        }
        methods {
            inst fn CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::GameplayServerConfiguration;
            static fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::GameplayServerConfiguration;
            inst fn Equals_ByRef0(other: __il::ByRef<crate::GlobalNamespace::GameplayServerConfiguration>) -> bool = "Equals";
            inst fn Equals_GameplayServerConfiguration1(other: crate::GlobalNamespace::GameplayServerConfiguration) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject2(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn WithMaxPlayerCount(maxPlayerCount: i32) -> crate::GlobalNamespace::GameplayServerConfiguration;
            inst fn _ctor(maxPlayerCount: i32, discoveryPolicy: crate::GlobalNamespace::DiscoveryPolicy, invitePolicy: crate::GlobalNamespace::InvitePolicy, gameplayServerMode: crate::GlobalNamespace::GameplayServerMode, songSelectionMode: crate::GlobalNamespace::SongSelectionMode, gameplayServerControlSettings: crate::GlobalNamespace::GameplayServerControlSettings) = ".ctor";
            static fn op_Equality(a: __il::ByRef<crate::GlobalNamespace::GameplayServerConfiguration>, b: __il::ByRef<crate::GlobalNamespace::GameplayServerConfiguration>) -> bool;
            static fn op_Inequality(a: __il::ByRef<crate::GlobalNamespace::GameplayServerConfiguration>, b: __il::ByRef<crate::GlobalNamespace::GameplayServerConfiguration>) -> bool;
        }
    }
}
