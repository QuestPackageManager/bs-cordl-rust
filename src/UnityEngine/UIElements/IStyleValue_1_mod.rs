use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IStyleValue_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IStyleValue`1", feature = "UnityEngine+UIElements+IStyleValue_1")]
    interface IStyleValue_1<T>, contract = IStyleValue_1_Methods {
        methods {
            virtual(2) fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            virtual(0) fn get_value() -> T;
            virtual(3) fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            virtual(1) fn set_value(value: T);
        }
    }
}
