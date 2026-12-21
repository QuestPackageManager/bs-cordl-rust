use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+NormalizedStringDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "NormalizedStringDataContract", feature = "System+Runtime+Serialization+NormalizedStringDataContract")]
    class NormalizedStringDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
