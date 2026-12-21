use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ParamArrayAttribute")]
cordl_type! {
    #[il2cpp("System", "ParamArrayAttribute", feature = "System+ParamArrayAttribute")]
    class ParamArrayAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
