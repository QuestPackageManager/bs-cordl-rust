use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+LogicalCallContext")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "LogicalCallContext", feature = "System+Runtime+Remoting+Messaging+LogicalCallContext")]
    class LogicalCallContext: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_Datastore: __il::Gc<crate::System::Collections::Hashtable>,
            pub m_RemotingData: __il::Gc<crate::System::Runtime::Remoting::Messaging::CallContextRemotingData>,
            pub m_SecurityData: __il::Gc<crate::System::Runtime::Remoting::Messaging::CallContextSecurityData>,
            pub m_HostContext: __il::Gc<__il::Il2CppObject>,
            pub m_IsCorrelationMgr: bool,
        }
        types {
            #[cfg(feature = "System+Runtime+Remoting+Messaging+LogicalCallContext+Reader")]
            pub Reader = crate::System::Runtime::Remoting::Messaging::LogicalCallContext_Reader;
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetData(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn Merge(lc: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>);
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SetData(name: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Datastore() -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn get_HasInfo() -> bool;
            inst fn get_HasUserData() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+LogicalCallContext+Reader")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "LogicalCallContext/Reader", feature = "System+Runtime+Remoting+Messaging+LogicalCallContext+Reader")]
    struct LogicalCallContext_Reader {
        fields {
            pub m_ctx: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>,
        }
        methods {
            inst fn Clone() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>;
            inst fn GetData(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor(ctx: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>) = ".ctor";
            inst fn get_HasInfo() -> bool;
            inst fn get_IsNull() -> bool;
        }
    }
}
