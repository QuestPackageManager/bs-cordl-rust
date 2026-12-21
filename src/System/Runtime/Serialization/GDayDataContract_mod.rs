use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+GDayDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "GDayDataContract", feature = "System+Runtime+Serialization+GDayDataContract")]
    class GDayDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
