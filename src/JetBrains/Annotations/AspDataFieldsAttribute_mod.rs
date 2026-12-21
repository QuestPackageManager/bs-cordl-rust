use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AspDataFieldsAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AspDataFieldsAttribute", feature = "JetBrains+Annotations+AspDataFieldsAttribute")]
    class AspDataFieldsAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
