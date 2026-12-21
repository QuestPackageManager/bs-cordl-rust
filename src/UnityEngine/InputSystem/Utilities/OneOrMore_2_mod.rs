use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+OneOrMore_2")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "OneOrMore`2", feature = "UnityEngine+InputSystem+Utilities+OneOrMore_2")]
    struct OneOrMore_2<TValue, TList> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<TValue>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<TValue>,
            crate::System::Collections::Generic::IReadOnlyList_1<TValue>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_IsSingle: bool,
            pub m_Single: TValue,
            pub m_Multiple: TList,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Utilities+OneOrMore_2+Enumerator")]
            pub Enumerator = crate::UnityEngine::InputSystem::Utilities::OneOrMore_2_Enumerator<TValue, TList>;
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TValue>>;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_TList1(multiple: TList) = ".ctor";
            inst fn _ctor_TValue0(single: TValue) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> TValue;
            static fn op_Implicit_TList1(multiple: TList) -> crate::UnityEngine::InputSystem::Utilities::OneOrMore_2<TValue, TList> = "op_Implicit";
            static fn op_Implicit_TValue0(single: TValue) -> crate::UnityEngine::InputSystem::Utilities::OneOrMore_2<TValue, TList> = "op_Implicit";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+OneOrMore_2+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "OneOrMore`2/Enumerator", feature = "UnityEngine+InputSystem+Utilities+OneOrMore_2+Enumerator")]
    class OneOrMore_2_Enumerator<TValue, TList>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<TValue>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Index: i32,
            pub m_List: crate::UnityEngine::InputSystem::Utilities::OneOrMore_2<TValue, TList>,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New();
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor() = ".ctor";
            inst fn get_Current() -> TValue;
        }
    }
}
