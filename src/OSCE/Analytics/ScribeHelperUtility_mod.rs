use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Analytics+ScribeHelperUtility")]
cordl_type! {
    #[il2cpp("OSCE.Analytics", "ScribeHelperUtility", feature = "OSCE+Analytics+ScribeHelperUtility")]
    class ScribeHelperUtility: __il::Il2CppObject {
        consts {
            DOUBLE_TYPE_SCRIBE_KEY: &'static str = "double";
            FLOAT_TYPE_SCRIBE_KEY: &'static str = "float";
            INT_TYPE_SCRIBE_KEY: &'static str = "int";
            STRING_TYPE_SCRIBE_KEY: &'static str = "normal";
            STRING_VECTOR_SCRIBE_KEY: &'static str = "normvector";
        }
    }
}
