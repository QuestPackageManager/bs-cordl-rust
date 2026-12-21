use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+CallContextRemotingData")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "CallContextRemotingData", feature = "System+Runtime+Remoting+Messaging+CallContextRemotingData")]
    class CallContextRemotingData: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _logicalCallID: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_HasInfo() -> bool;
            inst fn get_LogicalCallID() -> __il::Gc<__il::Il2CppString>;
            inst fn set_LogicalCallID(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
