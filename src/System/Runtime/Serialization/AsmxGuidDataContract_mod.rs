use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+AsmxGuidDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "AsmxGuidDataContract", feature = "System+Runtime+Serialization+AsmxGuidDataContract")]
    class AsmxGuidDataContract: crate::System::Runtime::Serialization::GuidDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
