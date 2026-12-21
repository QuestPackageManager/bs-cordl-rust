use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TestCommandAttribute")]
cordl_type! {
    #[il2cpp("", "TestCommandAttribute", feature = "TestCommandAttribute")]
    class TestCommandAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
