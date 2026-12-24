use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+IPlayerEditorConnectionNative")]
cordl_type! {
    #[il2cpp("UnityEngine", "IPlayerEditorConnectionNative", feature = "UnityEngine+IPlayerEditorConnectionNative")]
    interface IPlayerEditorConnectionNative, contract = IPlayerEditorConnectionNative_Methods {
        methods {
            virtual(1) fn DisconnectAll();
            virtual(0) fn Initialize();
            virtual(7) fn IsConnected() -> bool;
            virtual(4) fn Poll();
            virtual(5) fn RegisterInternal(messageId: crate::System::Guid);
            virtual(2) fn SendMessage(messageId: crate::System::Guid, data: __il::Gc<__il::Il2CppArray<u8>>, playerId: i32);
            virtual(3) fn TrySendMessage(messageId: crate::System::Guid, data: __il::Gc<__il::Il2CppArray<u8>>, playerId: i32) -> bool;
            virtual(6) fn UnregisterInternal(messageId: crate::System::Guid);
        }
    }
}
