use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+GYearDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "GYearDataContract", feature = "System+Runtime+Serialization+GYearDataContract")]
    class GYearDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
