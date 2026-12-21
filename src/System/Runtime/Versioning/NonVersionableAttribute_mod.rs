use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Versioning+NonVersionableAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Versioning", "NonVersionableAttribute", feature = "System+Runtime+Versioning+NonVersionableAttribute")]
    class NonVersionableAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
