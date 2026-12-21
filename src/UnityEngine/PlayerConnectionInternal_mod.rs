use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PlayerConnectionInternal")]
cordl_type! {
    #[il2cpp("UnityEngine", "PlayerConnectionInternal", feature = "UnityEngine+PlayerConnectionInternal")]
    class PlayerConnectionInternal: __il::Il2CppObject {
        implements {
            crate::UnityEngine::IPlayerEditorConnectionNative,
        }
        methods {
            static fn DisconnectAll();
            static fn Initialize();
            static fn IsConnected() -> bool;
            ctor fn New();
            static fn PollInternal();
            static fn RegisterInternal(messageId: __il::Gc<__il::Il2CppString>);
            static fn RegisterInternal_Injected(messageId: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn SendMessage(messageId: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppArray<u8>>, playerId: i32);
            static fn SendMessage_Injected(messageId: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, data: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, playerId: i32);
            static fn TrySendMessage(messageId: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppArray<u8>>, playerId: i32) -> bool;
            static fn TrySendMessage_Injected(messageId: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, data: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, playerId: i32) -> bool;
            inst fn UnityEngine_IPlayerEditorConnectionNative_DisconnectAll() = "UnityEngine.IPlayerEditorConnectionNative.DisconnectAll";
            inst fn UnityEngine_IPlayerEditorConnectionNative_Initialize() = "UnityEngine.IPlayerEditorConnectionNative.Initialize";
            inst fn UnityEngine_IPlayerEditorConnectionNative_IsConnected() -> bool = "UnityEngine.IPlayerEditorConnectionNative.IsConnected";
            inst fn UnityEngine_IPlayerEditorConnectionNative_Poll() = "UnityEngine.IPlayerEditorConnectionNative.Poll";
            inst fn UnityEngine_IPlayerEditorConnectionNative_RegisterInternal(messageId: crate::System::Guid) = "UnityEngine.IPlayerEditorConnectionNative.RegisterInternal";
            inst fn UnityEngine_IPlayerEditorConnectionNative_SendMessage(messageId: crate::System::Guid, data: __il::Gc<__il::Il2CppArray<u8>>, playerId: i32) = "UnityEngine.IPlayerEditorConnectionNative.SendMessage";
            inst fn UnityEngine_IPlayerEditorConnectionNative_TrySendMessage(messageId: crate::System::Guid, data: __il::Gc<__il::Il2CppArray<u8>>, playerId: i32) -> bool = "UnityEngine.IPlayerEditorConnectionNative.TrySendMessage";
            inst fn UnityEngine_IPlayerEditorConnectionNative_UnregisterInternal(messageId: crate::System::Guid) = "UnityEngine.IPlayerEditorConnectionNative.UnregisterInternal";
            static fn UnregisterInternal(messageId: __il::Gc<__il::Il2CppString>);
            static fn UnregisterInternal_Injected(messageId: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn _ctor() = ".ctor";
        }
    }
}
