use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Metadata+SoapParameterAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Metadata", "SoapParameterAttribute", feature = "System+Runtime+Remoting+Metadata+SoapParameterAttribute")]
    class SoapParameterAttribute: crate::System::Runtime::Remoting::Metadata::SoapAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
