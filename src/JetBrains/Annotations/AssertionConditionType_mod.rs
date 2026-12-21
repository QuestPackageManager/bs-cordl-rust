use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AssertionConditionType")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AssertionConditionType")]
    enum AssertionConditionType: i32 {
        IS_FALSE = 1i32,
        IS_NOT_NULL = 3i32,
        IS_NULL = 2i32,
        IS_TRUE = 0i32,
    }
}
