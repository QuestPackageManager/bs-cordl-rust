use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+IntegerDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "IntegerDataContract", feature = "System+Runtime+Serialization+IntegerDataContract")]
    class IntegerDataContract: crate::System::Runtime::Serialization::LongDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
