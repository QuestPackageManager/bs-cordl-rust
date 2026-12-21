use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+IllogicalCallContext")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "IllogicalCallContext", feature = "System+Runtime+Remoting+Messaging+IllogicalCallContext")]
    class IllogicalCallContext: __il::Il2CppObject {
        fields {
            pub m_Datastore: __il::Gc<crate::System::Collections::Hashtable>,
            pub m_HostContext: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn CreateCopy() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IllogicalCallContext>;
            inst fn FreeNamedDataSlot(name: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Datastore() -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn get_HasUserData() -> bool;
            inst fn get_HostContext() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_HostContext(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
