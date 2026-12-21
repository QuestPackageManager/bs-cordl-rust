use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+InvokerParameterNameAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "InvokerParameterNameAttribute", feature = "JetBrains+Annotations+InvokerParameterNameAttribute")]
    class InvokerParameterNameAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
