use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+Tracing+NonEventAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics.Tracing", "NonEventAttribute", feature = "System+Diagnostics+Tracing+NonEventAttribute")]
    class NonEventAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
