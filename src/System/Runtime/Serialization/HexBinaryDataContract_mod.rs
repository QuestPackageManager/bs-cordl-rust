use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+HexBinaryDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "HexBinaryDataContract", feature = "System+Runtime+Serialization+HexBinaryDataContract")]
    class HexBinaryDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
