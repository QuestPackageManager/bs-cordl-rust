use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DateDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DateDataContract", feature = "System+Runtime+Serialization+DateDataContract")]
    class DateDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
