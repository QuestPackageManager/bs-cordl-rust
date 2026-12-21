use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting", feature = "UnityEngine+InputSystem+InputRemoting")]
    class InputRemoting: __il::Il2CppObject {
        implements {
            crate::System::IObservable_1<crate::UnityEngine::InputSystem::InputRemoting_Message>,
            crate::System::IObserver_1<crate::UnityEngine::InputSystem::InputRemoting_Message>,
        }
        fields {
            pub m_Flags: crate::UnityEngine::InputSystem::InputRemoting_Flags,
            pub m_LocalManager: __il::Gc<crate::UnityEngine::InputSystem::InputManager>,
            pub m_Subscribers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputRemoting_Subscriber>>>,
            pub m_Senders: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputRemoting_RemoteSender>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+ChangeUsageMsg")]
            pub ChangeUsageMsg = crate::UnityEngine::InputSystem::InputRemoting_ChangeUsageMsg;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+ConnectMsg")]
            pub ConnectMsg = crate::UnityEngine::InputSystem::InputRemoting_ConnectMsg;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+DisconnectMsg")]
            pub DisconnectMsg = crate::UnityEngine::InputSystem::InputRemoting_DisconnectMsg;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+Flags")]
            pub Flags = crate::UnityEngine::InputSystem::InputRemoting_Flags;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+Message")]
            pub Message = crate::UnityEngine::InputSystem::InputRemoting_Message;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+MessageType")]
            pub MessageType = crate::UnityEngine::InputSystem::InputRemoting_MessageType;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+NewDeviceMsg")]
            pub NewDeviceMsg = crate::UnityEngine::InputSystem::InputRemoting_NewDeviceMsg;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+NewEventsMsg")]
            pub NewEventsMsg = crate::UnityEngine::InputSystem::InputRemoting_NewEventsMsg;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+NewLayoutMsg")]
            pub NewLayoutMsg = crate::UnityEngine::InputSystem::InputRemoting_NewLayoutMsg;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+RemoteInputDevice")]
            pub RemoteInputDevice = crate::UnityEngine::InputSystem::InputRemoting_RemoteInputDevice;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+RemoteSender")]
            pub RemoteSender = crate::UnityEngine::InputSystem::InputRemoting_RemoteSender;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+RemoveDeviceMsg")]
            pub RemoveDeviceMsg = crate::UnityEngine::InputSystem::InputRemoting_RemoveDeviceMsg;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+StartSendingMsg")]
            pub StartSendingMsg = crate::UnityEngine::InputSystem::InputRemoting_StartSendingMsg;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+StopSendingMsg")]
            pub StopSendingMsg = crate::UnityEngine::InputSystem::InputRemoting_StopSendingMsg;
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+Subscriber")]
            pub Subscriber = crate::UnityEngine::InputSystem::InputRemoting_Subscriber;
        }
        methods {
            static fn BuildLayoutNamespace(senderId: i32) -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            static fn DeserializeData<TData>(data: __il::Gc<__il::Il2CppArray<u8>>) -> TData;
            inst fn FindLocalDeviceId(remoteDeviceId: i32, senderIndex: i32) -> i32;
            inst fn FindOrCreateSenderRecord(senderId: i32) -> i32;
            ctor fn New(manager: __il::Gc<crate::UnityEngine::InputSystem::InputManager>, startSendingOnConnect: bool);
            inst fn RemoveRemoteDevices(participantId: i32);
            inst fn Send(msg: crate::UnityEngine::InputSystem::InputRemoting_Message);
            inst fn SendAllDevices();
            inst fn SendAllGeneratedLayouts();
            inst fn SendDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn SendDeviceChange(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, change: crate::UnityEngine::InputSystem::InputDeviceChange);
            inst fn SendEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn SendInitialMessages();
            inst fn SendLayout(layoutName: __il::Gc<__il::Il2CppString>);
            inst fn SendLayoutChange(layout: __il::Gc<__il::Il2CppString>, change: crate::UnityEngine::InputSystem::InputControlLayoutChange);
            static fn SerializeData<TData>(data: TData) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn StartSending();
            inst fn StopSending();
            inst fn Subscribe(observer: __il::Gc<crate::System::IObserver_1<crate::UnityEngine::InputSystem::InputRemoting_Message>>) -> __il::Gc<crate::System::IDisposable>;
            inst fn System_IObserver_UnityEngine_InputSystem_InputRemoting_Message__OnCompleted() = "System.IObserver<UnityEngine.InputSystem.InputRemoting.Message>.OnCompleted";
            inst fn System_IObserver_UnityEngine_InputSystem_InputRemoting_Message__OnError(error: __il::Gc<crate::System::Exception>) = "System.IObserver<UnityEngine.InputSystem.InputRemoting.Message>.OnError";
            inst fn System_IObserver_UnityEngine_InputSystem_InputRemoting_Message__OnNext(msg: crate::UnityEngine::InputSystem::InputRemoting_Message) = "System.IObserver<UnityEngine.InputSystem.InputRemoting.Message>.OnNext";
            inst fn TryGetDeviceByRemoteId(remoteDeviceId: i32, senderIndex: i32) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            inst fn _ctor(manager: __il::Gc<crate::UnityEngine::InputSystem::InputManager>, startSendingOnConnect: bool) = ".ctor";
            inst fn get_manager() -> __il::Gc<crate::UnityEngine::InputSystem::InputManager>;
            inst fn get_sending() -> bool;
            inst fn set_sending(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+ChangeUsageMsg")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/ChangeUsageMsg", feature = "UnityEngine+InputSystem+InputRemoting+ChangeUsageMsg")]
    class InputRemoting_ChangeUsageMsg: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+ChangeUsageMsg+Data")]
            pub Data = crate::UnityEngine::InputSystem::InputRemoting_ChangeUsageMsg_Data;
        }
        methods {
            static fn Create(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> crate::UnityEngine::InputSystem::InputRemoting_Message;
            static fn Process(receiver: __il::Gc<crate::UnityEngine::InputSystem::InputRemoting>, msg: crate::UnityEngine::InputSystem::InputRemoting_Message);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+ChangeUsageMsg+Data")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/ChangeUsageMsg/Data", feature = "UnityEngine+InputSystem+InputRemoting+ChangeUsageMsg+Data")]
    struct InputRemoting_ChangeUsageMsg_Data {
        fields {
            pub deviceId: i32,
            pub usages: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+ConnectMsg")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/ConnectMsg", feature = "UnityEngine+InputSystem+InputRemoting+ConnectMsg")]
    class InputRemoting_ConnectMsg: __il::Il2CppObject {
        methods {
            static fn Process(receiver: __il::Gc<crate::UnityEngine::InputSystem::InputRemoting>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+DisconnectMsg")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/DisconnectMsg", feature = "UnityEngine+InputSystem+InputRemoting+DisconnectMsg")]
    class InputRemoting_DisconnectMsg: __il::Il2CppObject {
        methods {
            static fn Process(receiver: __il::Gc<crate::UnityEngine::InputSystem::InputRemoting>, msg: crate::UnityEngine::InputSystem::InputRemoting_Message);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/Flags")]
    enum InputRemoting_Flags: i32 {
        Sending = 1i32,
        StartSendingOnConnect = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+Message")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/Message", feature = "UnityEngine+InputSystem+InputRemoting+Message")]
    struct InputRemoting_Message {
        fields {
            pub participantId: i32,
            pub _cordl_type: crate::UnityEngine::InputSystem::InputRemoting_MessageType,
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+MessageType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/MessageType")]
    enum InputRemoting_MessageType: i32 {
        ChangeUsages = 7i32,
        Connect = 0i32,
        Disconnect = 1i32,
        NewDevice = 3i32,
        NewEvents = 4i32,
        NewLayout = 2i32,
        RemoveDevice = 5i32,
        RemoveLayout = 6i32,
        StartSending = 8i32,
        StopSending = 9i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+NewDeviceMsg")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/NewDeviceMsg", feature = "UnityEngine+InputSystem+InputRemoting+NewDeviceMsg")]
    class InputRemoting_NewDeviceMsg: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+NewDeviceMsg+Data")]
            pub Data = crate::UnityEngine::InputSystem::InputRemoting_NewDeviceMsg_Data;
        }
        methods {
            static fn Create(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> crate::UnityEngine::InputSystem::InputRemoting_Message;
            static fn Process(receiver: __il::Gc<crate::UnityEngine::InputSystem::InputRemoting>, msg: crate::UnityEngine::InputSystem::InputRemoting_Message);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+NewDeviceMsg+Data")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/NewDeviceMsg/Data", feature = "UnityEngine+InputSystem+InputRemoting+NewDeviceMsg+Data")]
    struct InputRemoting_NewDeviceMsg_Data {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub layout: __il::Gc<__il::Il2CppString>,
            pub deviceId: i32,
            pub usages: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub description: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+NewEventsMsg")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/NewEventsMsg", feature = "UnityEngine+InputSystem+InputRemoting+NewEventsMsg")]
    class InputRemoting_NewEventsMsg: __il::Il2CppObject {
        methods {
            static fn Create(events: __il::Gc<__il::Il2CppObject>, eventCount: i32) -> crate::UnityEngine::InputSystem::InputRemoting_Message;
            static fn CreateResetEvent(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, isHardReset: bool) -> crate::UnityEngine::InputSystem::InputRemoting_Message;
            static fn CreateStateEvent(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> crate::UnityEngine::InputSystem::InputRemoting_Message;
            static fn Process(receiver: __il::Gc<crate::UnityEngine::InputSystem::InputRemoting>, msg: crate::UnityEngine::InputSystem::InputRemoting_Message);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+NewLayoutMsg")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/NewLayoutMsg", feature = "UnityEngine+InputSystem+InputRemoting+NewLayoutMsg")]
    class InputRemoting_NewLayoutMsg: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputRemoting+NewLayoutMsg+Data")]
            pub Data = crate::UnityEngine::InputSystem::InputRemoting_NewLayoutMsg_Data;
        }
        methods {
            static fn Create(sender: __il::Gc<crate::UnityEngine::InputSystem::InputRemoting>, layoutName: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputRemoting_Message>;
            static fn Process(receiver: __il::Gc<crate::UnityEngine::InputSystem::InputRemoting>, msg: crate::UnityEngine::InputSystem::InputRemoting_Message);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+NewLayoutMsg+Data")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/NewLayoutMsg/Data", feature = "UnityEngine+InputSystem+InputRemoting+NewLayoutMsg+Data")]
    struct InputRemoting_NewLayoutMsg_Data {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub layoutJson: __il::Gc<__il::Il2CppString>,
            pub isOverride: bool,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+RemoteInputDevice")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/RemoteInputDevice", feature = "UnityEngine+InputSystem+InputRemoting+RemoteInputDevice")]
    struct InputRemoting_RemoteInputDevice {
        fields {
            pub remoteId: i32,
            pub localId: i32,
            pub description: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+RemoteSender")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/RemoteSender", feature = "UnityEngine+InputSystem+InputRemoting+RemoteSender")]
    struct InputRemoting_RemoteSender {
        fields {
            pub senderId: i32,
            pub layouts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Utilities::InternedString>>,
            pub devices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputRemoting_RemoteInputDevice>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+RemoveDeviceMsg")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/RemoveDeviceMsg", feature = "UnityEngine+InputSystem+InputRemoting+RemoveDeviceMsg")]
    class InputRemoting_RemoveDeviceMsg: __il::Il2CppObject {
        methods {
            static fn Create(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> crate::UnityEngine::InputSystem::InputRemoting_Message;
            static fn Process(receiver: __il::Gc<crate::UnityEngine::InputSystem::InputRemoting>, msg: crate::UnityEngine::InputSystem::InputRemoting_Message);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+StartSendingMsg")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/StartSendingMsg", feature = "UnityEngine+InputSystem+InputRemoting+StartSendingMsg")]
    class InputRemoting_StartSendingMsg: __il::Il2CppObject {
        methods {
            static fn Process(receiver: __il::Gc<crate::UnityEngine::InputSystem::InputRemoting>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+StopSendingMsg")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/StopSendingMsg", feature = "UnityEngine+InputSystem+InputRemoting+StopSendingMsg")]
    class InputRemoting_StopSendingMsg: __il::Il2CppObject {
        methods {
            static fn Process(receiver: __il::Gc<crate::UnityEngine::InputSystem::InputRemoting>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputRemoting+Subscriber")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputRemoting/Subscriber", feature = "UnityEngine+InputSystem+InputRemoting+Subscriber")]
    class InputRemoting_Subscriber: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub owner: __il::Gc<crate::UnityEngine::InputSystem::InputRemoting>,
            pub observer: __il::Gc<crate::System::IObserver_1<crate::UnityEngine::InputSystem::InputRemoting_Message>>,
        }
        methods {
            inst fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
