use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+NCNameDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "NCNameDataContract", feature = "System+Runtime+Serialization+NCNameDataContract")]
    class NCNameDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
