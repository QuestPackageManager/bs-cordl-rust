use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+IDREFDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "IDREFDataContract", feature = "System+Runtime+Serialization+IDREFDataContract")]
    class IDREFDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
