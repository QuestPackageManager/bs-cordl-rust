use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+TerminatesProgramAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "TerminatesProgramAttribute", feature = "JetBrains+Annotations+TerminatesProgramAttribute")]
    class TerminatesProgramAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
