use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+OnSerializingAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "OnSerializingAttribute", feature = "System+Runtime+Serialization+OnSerializingAttribute")]
    class OnSerializingAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
