use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+ReadOnlyAttribute")]
cordl_type! {
    #[il2cpp("Unity.Collections", "ReadOnlyAttribute", feature = "Unity+Collections+ReadOnlyAttribute")]
    class ReadOnlyAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
