use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XsDurationDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XsDurationDataContract", feature = "System+Runtime+Serialization+XsDurationDataContract")]
    class XsDurationDataContract: crate::System::Runtime::Serialization::TimeSpanDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
