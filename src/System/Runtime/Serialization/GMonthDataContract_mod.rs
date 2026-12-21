use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+GMonthDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "GMonthDataContract", feature = "System+Runtime+Serialization+GMonthDataContract")]
    class GMonthDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
