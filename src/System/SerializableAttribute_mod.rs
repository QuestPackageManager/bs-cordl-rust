use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+SerializableAttribute")]
cordl_type! {
    #[il2cpp("System", "SerializableAttribute", feature = "System+SerializableAttribute")]
    class SerializableAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
