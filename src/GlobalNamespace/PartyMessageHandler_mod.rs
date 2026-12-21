use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PartyMessageHandler")]
cordl_type! {
    #[il2cpp("", "PartyMessageHandler", feature = "PartyMessageHandler")]
    class PartyMessageHandler: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _serializer: __il::Gc<crate::GlobalNamespace::NetworkPacketSerializer_2<crate::GlobalNamespace::PartyMessageHandler_MessageType, __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
            pub _connectedPlayerManager: __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>,
            pub connectToMasterServerEvent: __il::Gc<crate::GlobalNamespace::PartyMessageHandler_ConnectToMasterServerDelegate>,
        }
        types {
            #[cfg(feature = "PartyMessageHandler+ConnectToMasterServerDelegate")]
            pub ConnectToMasterServerDelegate = crate::GlobalNamespace::PartyMessageHandler_ConnectToMasterServerDelegate;
            #[cfg(feature = "PartyMessageHandler+ConnectToMasterServerMessage")]
            pub ConnectToMasterServerMessage = crate::GlobalNamespace::PartyMessageHandler_ConnectToMasterServerMessage;
            #[cfg(feature = "PartyMessageHandler+MessageType")]
            pub MessageType = crate::GlobalNamespace::PartyMessageHandler_MessageType;
            #[cfg(feature = "PartyMessageHandler+ServerStatusUpdatedDelegate")]
            pub ServerStatusUpdatedDelegate = crate::GlobalNamespace::PartyMessageHandler_ServerStatusUpdatedDelegate;
        }
        methods {
            inst fn ConnectToMasterServer(secret: __il::Gc<__il::Il2CppString>);
            inst fn Dispose();
            inst fn HandleConnectToMasterServer(packet: __il::Gc<crate::GlobalNamespace::PartyMessageHandler_ConnectToMasterServerMessage>);
            ctor fn New(connectedPlayerManager: __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>);
            inst fn _ctor(connectedPlayerManager: __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>) = ".ctor";
            inst fn add_connectToMasterServerEvent(value: __il::Gc<crate::GlobalNamespace::PartyMessageHandler_ConnectToMasterServerDelegate>);
            inst fn remove_connectToMasterServerEvent(value: __il::Gc<crate::GlobalNamespace::PartyMessageHandler_ConnectToMasterServerDelegate>);
        }
    }
}
#[cfg(feature = "cordl_class_PartyMessageHandler+ConnectToMasterServerDelegate")]
cordl_type! {
    #[il2cpp("", "PartyMessageHandler/ConnectToMasterServerDelegate", feature = "PartyMessageHandler+ConnectToMasterServerDelegate")]
    class PartyMessageHandler_ConnectToMasterServerDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(secret: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(secret: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PartyMessageHandler+ConnectToMasterServerMessage")]
cordl_type! {
    #[il2cpp("", "PartyMessageHandler/ConnectToMasterServerMessage", feature = "PartyMessageHandler+ConnectToMasterServerMessage")]
    class PartyMessageHandler_ConnectToMasterServerMessage: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub secret: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(secret: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::PartyMessageHandler_ConnectToMasterServerMessage>;
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<__il::Gc<crate::GlobalNamespace::PartyMessageHandler_ConnectToMasterServerMessage>>>;
        }
    }
}
#[cfg(feature = "cordl_class_PartyMessageHandler+MessageType")]
cordl_type! {
    #[il2cpp("", "PartyMessageHandler/MessageType")]
    enum PartyMessageHandler_MessageType: i32 {
        ConnectToMasterServer = 0i32,
    }
}
#[cfg(feature = "cordl_class_PartyMessageHandler+ServerStatusUpdatedDelegate")]
cordl_type! {
    #[il2cpp("", "PartyMessageHandler/ServerStatusUpdatedDelegate", feature = "PartyMessageHandler+ServerStatusUpdatedDelegate")]
    class PartyMessageHandler_ServerStatusUpdatedDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
