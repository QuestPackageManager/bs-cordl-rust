use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+PlayerConnection+PlayerConnection")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking.PlayerConnection", "PlayerConnection", feature = "UnityEngine+Networking+PlayerConnection+PlayerConnection")]
    class PlayerConnection: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::UnityEngine::Networking::PlayerConnection::IEditorPlayerConnection,
        }
        fields {
            pub m_PlayerEditorConnectionEvents: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::PlayerEditorConnectionEvents>,
            pub m_connectedPlayers: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_IsInitilized: bool,
        }
        methods {
            inst fn BlockUntilRecvMsg(messageId: crate::System::Guid, timeout: i32) -> bool;
            static fn ConnectedCallbackInternal(playerId: i32);
            static fn CreateInstance() -> __il::Gc<crate::UnityEngine::Networking::PlayerConnection::PlayerConnection>;
            inst fn DisconnectAll();
            static fn DisconnectedCallback(playerId: i32);
            inst fn GetConnectionNativeApi() -> __il::Gc<crate::UnityEngine::IPlayerEditorConnectionNative>;
            static fn MessageCallbackInternal(data: crate::System::IntPtr, _cordl_size: u64, guid: u64, messageId: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn OnEnable();
            inst fn Register(messageId: crate::System::Guid, callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<__il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>>>);
            inst fn RegisterConnection(callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<i32>>);
            inst fn RegisterDisconnection(callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<i32>>);
            inst fn Send(messageId: crate::System::Guid, data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn TrySend(messageId: crate::System::Guid, data: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn Unregister(messageId: crate::System::Guid, callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<__il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>>>);
            inst fn UnregisterConnection(callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<i32>>);
            inst fn UnregisterDisconnection(callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<i32>>);
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::UnityEngine::Networking::PlayerConnection::PlayerConnection>;
            inst fn get_isConnected() -> bool;
        }
    }
}
