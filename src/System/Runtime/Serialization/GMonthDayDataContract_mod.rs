use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+GMonthDayDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "GMonthDayDataContract", feature = "System+Runtime+Serialization+GMonthDayDataContract")]
    class GMonthDayDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
