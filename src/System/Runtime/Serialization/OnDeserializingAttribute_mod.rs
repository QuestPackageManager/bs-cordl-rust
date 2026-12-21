use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+OnDeserializingAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "OnDeserializingAttribute", feature = "System+Runtime+Serialization+OnDeserializingAttribute")]
    class OnDeserializingAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
