use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerLobbyPermissionConfigurationNetSerializable")]
cordl_type! {
    #[il2cpp("", "PlayerLobbyPermissionConfigurationNetSerializable", feature = "PlayerLobbyPermissionConfigurationNetSerializable")]
    class PlayerLobbyPermissionConfigurationNetSerializable: crate::GlobalNamespace::PoolableSerializable {
        fields {
            pub _userId: __il::Gc<__il::Il2CppString>,
            pub _isServerOwner: bool,
            pub _hasRecommendBeatmapsPermission: bool,
            pub _hasRecommendGameplayModifiersPermission: bool,
            pub _hasKickVotePermission: bool,
            pub _hasInvitePermission: bool,
        }
        methods {
            virtual(11) fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(userId: __il::Gc<__il::Il2CppString>, isServerOwner: bool, hasRecommendBeatmapsPermission: bool, hasRecommendGameplayModifiersPermission: bool, hasKickVotePermission: bool, hasInvitePermission: bool) -> __il::Gc<crate::GlobalNamespace::PlayerLobbyPermissionConfigurationNetSerializable>;
            ctor fn New();
            static fn Obtain() -> __il::Gc<crate::GlobalNamespace::PlayerLobbyPermissionConfigurationNetSerializable>;
            virtual(10) fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            inst fn get_hasInvitePermission() -> bool;
            inst fn get_hasKickVotePermission() -> bool;
            inst fn get_hasRecommendBeatmapsPermission() -> bool;
            inst fn get_hasRecommendGameplayModifiersPermission() -> bool;
            inst fn get_isServerOwner() -> bool;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
