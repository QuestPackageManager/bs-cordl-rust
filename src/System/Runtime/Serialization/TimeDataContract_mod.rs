use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+TimeDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "TimeDataContract", feature = "System+Runtime+Serialization+TimeDataContract")]
    class TimeDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
