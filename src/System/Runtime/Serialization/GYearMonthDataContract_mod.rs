use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+GYearMonthDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "GYearMonthDataContract", feature = "System+Runtime+Serialization+GYearMonthDataContract")]
    class GYearMonthDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
