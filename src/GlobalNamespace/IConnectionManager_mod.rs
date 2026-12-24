use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IConnectionManager")]
cordl_type! {
    #[il2cpp("", "IConnectionManager", feature = "IConnectionManager")]
    interface IConnectionManager, contract = IConnectionManager_Methods {
        implements {
            crate::GlobalNamespace::IPollable,
            crate::System::IAsyncDisposable,
            crate::System::IDisposable,
        }
        methods {
            virtual(26) fn Disconnect(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            virtual(27) fn GetConnection(index: i32) -> __il::Gc<crate::GlobalNamespace::IConnection>;
            virtual(25) fn Init<T>(initParams: __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<T>>) -> bool;
            virtual(24) fn SendToAll_IConnection1(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod, excludingConnection: __il::Gc<crate::GlobalNamespace::IConnection>) = "SendToAll";
            virtual(23) fn SendToAll_NetDataWriter_DeliveryMethod0(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod) = "SendToAll";
            virtual(2) fn add_onConnectedEvent(value: __il::Gc<crate::System::Action>);
            virtual(8) fn add_onConnectionConnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IConnection>>>);
            virtual(10) fn add_onConnectionDisconnectedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IConnection>, crate::GlobalNamespace::DisconnectedReason>>);
            virtual(6) fn add_onConnectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            virtual(4) fn add_onDisconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            virtual(0) fn add_onInitializedEvent(value: __il::Gc<crate::System::Action>);
            virtual(12) fn add_onReceivedDataEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::IConnection>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, crate::BGNet::Core::DeliveryMethod>>);
            virtual(22) fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn get_connectionCount() -> i32;
            virtual(16) fn get_isConnected() -> bool;
            virtual(17) fn get_isConnecting() -> bool;
            virtual(20) fn get_isConnectionOwner() -> bool;
            virtual(18) fn get_isDisconnecting() -> bool;
            virtual(21) fn get_isDisposed() -> bool;
            virtual(14) fn get_userId() -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn get_userName() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn remove_onConnectedEvent(value: __il::Gc<crate::System::Action>);
            virtual(9) fn remove_onConnectionConnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IConnection>>>);
            virtual(11) fn remove_onConnectionDisconnectedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IConnection>, crate::GlobalNamespace::DisconnectedReason>>);
            virtual(7) fn remove_onConnectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            virtual(5) fn remove_onDisconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            virtual(1) fn remove_onInitializedEvent(value: __il::Gc<crate::System::Action>);
            virtual(13) fn remove_onReceivedDataEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::IConnection>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, crate::BGNet::Core::DeliveryMethod>>);
        }
    }
}
