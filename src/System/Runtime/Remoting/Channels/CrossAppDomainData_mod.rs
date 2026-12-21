use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+CrossAppDomainData")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "CrossAppDomainData", feature = "System+Runtime+Remoting+Channels+CrossAppDomainData")]
    class CrossAppDomainData: __il::Il2CppObject {
        fields {
            pub _ContextID: __il::Gc<__il::Il2CppObject>,
            pub _DomainID: i32,
            pub _processGuid: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(domainId: i32);
            inst fn _ctor(domainId: i32) = ".ctor";
            inst fn get_DomainID() -> i32;
            inst fn get_ProcessID() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
