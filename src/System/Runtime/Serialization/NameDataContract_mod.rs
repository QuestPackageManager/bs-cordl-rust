use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+NameDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "NameDataContract", feature = "System+Runtime+Serialization+NameDataContract")]
    class NameDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
