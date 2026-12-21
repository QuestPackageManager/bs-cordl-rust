use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+InternalRemotingServices")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "InternalRemotingServices", feature = "System+Runtime+Remoting+InternalRemotingServices")]
    class InternalRemotingServices: __il::Il2CppObject {
        methods {
            static fn GetCachedSoapAttribute(reflectionObject: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Runtime::Remoting::Metadata::SoapAttribute>;
        }
    }
}
