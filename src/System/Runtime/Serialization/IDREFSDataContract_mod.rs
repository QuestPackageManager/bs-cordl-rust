use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+IDREFSDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "IDREFSDataContract", feature = "System+Runtime+Serialization+IDREFSDataContract")]
    class IDREFSDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
