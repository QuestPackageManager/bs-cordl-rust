use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleCursor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleCursor", feature = "UnityEngine+UIElements+StyleCursor")]
    struct StyleCursor {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleCursor>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::Cursor>,
        }
        fields {
            pub m_Value: crate::UnityEngine::UIElements::Cursor,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleCursor0(other: crate::UnityEngine::UIElements::StyleCursor) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Cursor0(v: crate::UnityEngine::UIElements::Cursor) = ".ctor";
            inst fn _ctor_Cursor_StyleKeyword2(v: crate::UnityEngine::UIElements::Cursor, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::Cursor;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleCursor, rhs: crate::UnityEngine::UIElements::StyleCursor) -> bool;
            static fn op_Implicit_Cursor1(v: crate::UnityEngine::UIElements::Cursor) -> crate::UnityEngine::UIElements::StyleCursor = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleCursor = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::Cursor);
        }
    }
}
