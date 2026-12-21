use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleList_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleList`1", feature = "UnityEngine+UIElements+StyleList_1")]
    struct StyleList_1<T> {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleList_1<T>>,
            crate::UnityEngine::UIElements::IStyleValue_1<__il::Gc<crate::System::Collections::Generic::List_1<T>>>,
        }
        fields {
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
            pub m_Value: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleList_1_0(other: crate::UnityEngine::UIElements::StyleList_1<T>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_List_1_0(v: __il::Gc<crate::System::Collections::Generic::List_1<T>>) = ".ctor";
            inst fn _ctor_List_1_StyleKeyword2(v: __il::Gc<crate::System::Collections::Generic::List_1<T>>, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleList_1<T>, rhs: crate::UnityEngine::UIElements::StyleList_1<T>) -> bool;
            static fn op_Implicit_List_1_1(v: __il::Gc<crate::System::Collections::Generic::List_1<T>>) -> crate::UnityEngine::UIElements::StyleList_1<T> = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleList_1<T> = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
        }
    }
}
