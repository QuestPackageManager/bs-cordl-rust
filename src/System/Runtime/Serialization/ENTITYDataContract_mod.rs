use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ENTITYDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ENTITYDataContract", feature = "System+Runtime+Serialization+ENTITYDataContract")]
    class ENTITYDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
