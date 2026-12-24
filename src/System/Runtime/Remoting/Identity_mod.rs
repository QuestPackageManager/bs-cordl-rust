use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Identity")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "Identity", feature = "System+Runtime+Remoting+Identity")]
    class Identity: __il::Il2CppObject, contract = Identity_Methods {
        fields {
            pub _objectUri: __il::Gc<__il::Il2CppString>,
            pub _channelSink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>,
            pub _envoySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>,
            pub _clientDynamicProperties: __il::Gc<crate::System::Runtime::Remoting::Contexts::DynamicPropertyCollection>,
            pub _serverDynamicProperties: __il::Gc<crate::System::Runtime::Remoting::Contexts::DynamicPropertyCollection>,
            pub _objRef: __il::Gc<crate::System::Runtime::Remoting::ObjRef>,
            pub _disposed: bool,
        }
        methods {
            abstract(4) fn CreateObjRef(requestedType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Remoting::ObjRef>;
            ctor fn New(objectUri: __il::Gc<__il::Il2CppString>);
            inst fn NotifyClientDynamicSinks(start: bool, req_msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, client_site: bool, _cordl_async: bool);
            inst fn NotifyServerDynamicSinks(start: bool, req_msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, client_site: bool, _cordl_async: bool);
            inst fn _ctor(objectUri: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_ChannelSink() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
            inst fn get_ClientDynamicProperties() -> __il::Gc<crate::System::Runtime::Remoting::Contexts::DynamicPropertyCollection>;
            inst fn get_Disposed() -> bool;
            inst fn get_EnvoySink() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
            inst fn get_HasServerDynamicSinks() -> bool;
            inst fn get_IsConnected() -> bool;
            inst fn get_ObjectUri() -> __il::Gc<__il::Il2CppString>;
            inst fn set_ChannelSink(value: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>);
            inst fn set_Disposed(value: bool);
            inst fn set_ObjectUri(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
