use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+NonNegativeIntegerDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "NonNegativeIntegerDataContract", feature = "System+Runtime+Serialization+NonNegativeIntegerDataContract")]
    class NonNegativeIntegerDataContract: crate::System::Runtime::Serialization::LongDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
