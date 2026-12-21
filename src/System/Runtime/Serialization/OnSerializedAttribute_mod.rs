use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+OnSerializedAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "OnSerializedAttribute", feature = "System+Runtime+Serialization+OnSerializedAttribute")]
    class OnSerializedAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
