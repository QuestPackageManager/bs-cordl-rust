use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+RegexPatternAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "RegexPatternAttribute", feature = "JetBrains+Annotations+RegexPatternAttribute")]
    class RegexPatternAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
