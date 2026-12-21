use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+WriteOnlyAttribute")]
cordl_type! {
    #[il2cpp("Unity.Collections", "WriteOnlyAttribute", feature = "Unity+Collections+WriteOnlyAttribute")]
    class WriteOnlyAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
