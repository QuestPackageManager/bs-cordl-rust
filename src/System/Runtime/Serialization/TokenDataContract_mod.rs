use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+TokenDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "TokenDataContract", feature = "System+Runtime+Serialization+TokenDataContract")]
    class TokenDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
