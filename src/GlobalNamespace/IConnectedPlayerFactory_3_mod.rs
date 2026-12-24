use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IConnectedPlayerFactory_3")]
cordl_type! {
    #[il2cpp("", "IConnectedPlayerFactory`3", feature = "IConnectedPlayerFactory_3")]
    interface IConnectedPlayerFactory_3<TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>, contract = IConnectedPlayerFactory_3_Methods {
        methods {
            virtual(1) fn CreateDirectlyConnectedPlayer(manager: __il::Gc<crate::GlobalNamespace::ConnectedPlayerManager_3<TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>>, connectionId: u8, connection: __il::Gc<crate::GlobalNamespace::IConnection>) -> TConnectedPlayerImpl;
            virtual(0) fn CreateLocalPlayer(manager: __il::Gc<crate::GlobalNamespace::ConnectedPlayerManager_3<TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, publicEncryptionKey: __il::Gc<__il::Il2CppArray<u8>>, random: __il::Gc<__il::Il2CppArray<u8>>, compatibilityVersion: __il::Gc<__il::Il2CppString>) -> TConnectedPlayerImpl;
            virtual(2) fn CreateRemoteConnectedPlayer(manager: __il::Gc<crate::GlobalNamespace::ConnectedPlayerManager_3<TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>>, connectionId: u8, packet: __il::Gc<crate::GlobalNamespace::PlayerConnectedPacket>, parent: TConnectedPlayerImpl) -> TConnectedPlayerImpl;
        }
    }
}
