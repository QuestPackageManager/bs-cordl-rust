use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+CallContextSecurityData")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "CallContextSecurityData", feature = "System+Runtime+Remoting+Messaging+CallContextSecurityData")]
    class CallContextSecurityData: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _principal: __il::Gc<crate::System::Security::Principal::IPrincipal>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_HasInfo() -> bool;
        }
    }
}
