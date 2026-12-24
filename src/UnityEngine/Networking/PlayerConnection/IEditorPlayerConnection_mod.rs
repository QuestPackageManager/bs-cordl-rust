use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+PlayerConnection+IEditorPlayerConnection")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking.PlayerConnection", "IEditorPlayerConnection", feature = "UnityEngine+Networking+PlayerConnection+IEditorPlayerConnection")]
    interface IEditorPlayerConnection, contract = IEditorPlayerConnection_Methods {
        methods {
            virtual(0) fn Register(messageId: crate::System::Guid, callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<__il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>>>);
            virtual(1) fn RegisterConnection(callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<i32>>);
            virtual(2) fn RegisterDisconnection(callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<i32>>);
            virtual(3) fn Send(messageId: crate::System::Guid, data: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
