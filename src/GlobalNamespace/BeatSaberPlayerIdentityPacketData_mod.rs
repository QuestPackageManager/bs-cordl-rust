use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaberPlayerIdentityPacketData")]
cordl_type! {
    #[il2cpp("", "BeatSaberPlayerIdentityPacketData", feature = "BeatSaberPlayerIdentityPacketData")]
    struct BeatSaberPlayerIdentityPacketData {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub playerAvatar: crate::GlobalNamespace::MultiplayerAvatarsData,
            pub activeHand: crate::GlobalNamespace::MultiplayerActiveHand,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor(playerAvatar: crate::GlobalNamespace::MultiplayerAvatarsData, activeHand: crate::GlobalNamespace::MultiplayerActiveHand) = ".ctor";
        }
    }
}
