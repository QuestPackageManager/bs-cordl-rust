use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+IDDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "IDDataContract", feature = "System+Runtime+Serialization+IDDataContract")]
    class IDDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
