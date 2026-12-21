use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+PlayerConnection+PlayerEditorConnectionEvents")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking.PlayerConnection", "PlayerEditorConnectionEvents", feature = "UnityEngine+Networking+PlayerConnection+PlayerEditorConnectionEvents")]
    class PlayerEditorConnectionEvents: __il::Il2CppObject {
        fields {
            pub m_MessageTypeSubscribers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Networking::PlayerConnection::PlayerEditorConnectionEvents_MessageTypeSubscribers>>>,
            pub m_SubscriberLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::Guid, __il::Gc<crate::UnityEngine::Networking::PlayerConnection::PlayerEditorConnectionEvents_MessageTypeSubscribers>>>,
            pub connectionEvent: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::PlayerEditorConnectionEvents_ConnectionChangeEvent>,
            pub disconnectionEvent: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::PlayerEditorConnectionEvents_ConnectionChangeEvent>,
        }
        types {
            #[cfg(feature = "UnityEngine+Networking+PlayerConnection+PlayerEditorConnectionEvents+ConnectionChangeEvent")]
            pub ConnectionChangeEvent = crate::UnityEngine::Networking::PlayerConnection::PlayerEditorConnectionEvents_ConnectionChangeEvent;
            #[cfg(feature = "UnityEngine+Networking+PlayerConnection+PlayerEditorConnectionEvents+MessageEvent")]
            pub MessageEvent = crate::UnityEngine::Networking::PlayerConnection::PlayerEditorConnectionEvents_MessageEvent;
            #[cfg(feature = "UnityEngine+Networking+PlayerConnection+PlayerEditorConnectionEvents+MessageTypeSubscribers")]
            pub MessageTypeSubscribers = crate::UnityEngine::Networking::PlayerConnection::PlayerEditorConnectionEvents_MessageTypeSubscribers;
        }
        methods {
            inst fn AddAndCreate(messageId: crate::System::Guid) -> __il::Gc<crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>>>;
            inst fn BuildLookup();
            inst fn InvokeMessageIdSubscribers(messageId: crate::System::Guid, data: __il::Gc<__il::Il2CppArray<u8>>, playerId: i32);
            ctor fn New();
            inst fn UnregisterManagedCallback(messageId: crate::System::Guid, callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<__il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_messageTypeSubscribers() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::Networking::PlayerConnection::PlayerEditorConnectionEvents_MessageTypeSubscribers>>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Networking+PlayerConnection+PlayerEditorConnectionEvents+ConnectionChangeEvent"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Networking.PlayerConnection", "PlayerEditorConnectionEvents/ConnectionChangeEvent", feature = "UnityEngine+Networking+PlayerConnection+PlayerEditorConnectionEvents+ConnectionChangeEvent")]
    class PlayerEditorConnectionEvents_ConnectionChangeEvent: crate::UnityEngine::Events::UnityEvent_1<i32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Networking+PlayerConnection+PlayerEditorConnectionEvents+MessageEvent"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Networking.PlayerConnection", "PlayerEditorConnectionEvents/MessageEvent", feature = "UnityEngine+Networking+PlayerConnection+PlayerEditorConnectionEvents+MessageEvent")]
    class PlayerEditorConnectionEvents_MessageEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Networking+PlayerConnection+PlayerEditorConnectionEvents+MessageTypeSubscribers"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Networking.PlayerConnection", "PlayerEditorConnectionEvents/MessageTypeSubscribers", feature = "UnityEngine+Networking+PlayerConnection+PlayerEditorConnectionEvents+MessageTypeSubscribers")]
    class PlayerEditorConnectionEvents_MessageTypeSubscribers: __il::Il2CppObject {
        fields {
            pub m_messageTypeId: __il::Gc<__il::Il2CppString>,
            pub subscriberCount: i32,
            pub messageCallback: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::PlayerEditorConnectionEvents_MessageEvent>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_MessageTypeId() -> crate::System::Guid;
            inst fn set_MessageTypeId(value: crate::System::Guid);
        }
    }
}
