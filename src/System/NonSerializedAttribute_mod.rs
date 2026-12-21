use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+NonSerializedAttribute")]
cordl_type! {
    #[il2cpp("System", "NonSerializedAttribute", feature = "System+NonSerializedAttribute")]
    class NonSerializedAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
