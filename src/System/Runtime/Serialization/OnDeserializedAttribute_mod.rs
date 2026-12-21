use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+OnDeserializedAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "OnDeserializedAttribute", feature = "System+Runtime+Serialization+OnDeserializedAttribute")]
    class OnDeserializedAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
