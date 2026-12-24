use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+RemoteInputPlayerConnection")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "RemoteInputPlayerConnection", feature = "UnityEngine+InputSystem+RemoteInputPlayerConnection")]
    class RemoteInputPlayerConnection: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::System::IObservable_1<crate::UnityEngine::InputSystem::InputRemoting_Message>,
            crate::System::IObserver_1<crate::UnityEngine::InputSystem::InputRemoting_Message>,
        }
        fields {
            pub m_Connection: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::IEditorPlayerConnection>,
            pub m_Subscribers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::RemoteInputPlayerConnection_Subscriber>>>,
            pub m_ConnectedIds: __il::Gc<__il::Il2CppArray<i32>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+RemoteInputPlayerConnection+Subscriber")]
            pub Subscriber = crate::UnityEngine::InputSystem::RemoteInputPlayerConnection_Subscriber;
        }
        methods {
            inst fn Bind(connection: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::IEditorPlayerConnection>, isConnected: bool);
            ctor fn New();
            inst fn OnChangeUsages(args: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>);
            inst fn OnConnected(id: i32);
            inst fn OnDisconnected(id: i32);
            inst fn OnNewDevice(args: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>);
            inst fn OnNewEvents(args: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>);
            inst fn OnNewLayout(args: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>);
            inst fn OnRemoveDevice(args: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>);
            inst fn OnStartSending(args: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>);
            inst fn OnStopSending(args: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>);
            inst fn SendToSubscribers(_cordl_type: crate::UnityEngine::InputSystem::InputRemoting_MessageType, args: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>);
            inst fn Subscribe(observer: __il::Gc<crate::System::IObserver_1<crate::UnityEngine::InputSystem::InputRemoting_Message>>) -> __il::Gc<crate::System::IDisposable>;
            inst fn System_IObserver_UnityEngine_InputSystem_InputRemoting_Message__OnCompleted() = "System.IObserver<UnityEngine.InputSystem.InputRemoting.Message>.OnCompleted";
            inst fn System_IObserver_UnityEngine_InputSystem_InputRemoting_Message__OnError(error: __il::Gc<crate::System::Exception>) = "System.IObserver<UnityEngine.InputSystem.InputRemoting.Message>.OnError";
            inst fn System_IObserver_UnityEngine_InputSystem_InputRemoting_Message__OnNext(msg: crate::UnityEngine::InputSystem::InputRemoting_Message) = "System.IObserver<UnityEngine.InputSystem.InputRemoting.Message>.OnNext";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+RemoteInputPlayerConnection+Subscriber")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "RemoteInputPlayerConnection/Subscriber", feature = "UnityEngine+InputSystem+RemoteInputPlayerConnection+Subscriber")]
    class RemoteInputPlayerConnection_Subscriber: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub owner: __il::Gc<crate::UnityEngine::InputSystem::RemoteInputPlayerConnection>,
            pub observer: __il::Gc<crate::System::IObserver_1<crate::UnityEngine::InputSystem::InputRemoting_Message>>,
        }
        methods {
            inst fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
