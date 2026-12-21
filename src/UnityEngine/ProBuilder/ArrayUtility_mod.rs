use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ArrayUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ArrayUtility", feature = "UnityEngine+ProBuilder+ArrayUtility")]
    class ArrayUtility: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+ProBuilder+ArrayUtility+SearchRange")]
            pub SearchRange = crate::UnityEngine::ProBuilder::ArrayUtility_SearchRange;
        }
        methods {
            static fn Add<T>(arr: __il::Gc<__il::Il2CppArray<T>>, val: T) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn AddOrAppend<T, K>(dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<T, __il::Gc<crate::System::Collections::Generic::List_1<K>>>>, key: T, value: K);
            static fn AddOrAppendRange<T, K>(dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<T, __il::Gc<crate::System::Collections::Generic::List_1<K>>>>, key: T, value: __il::Gc<crate::System::Collections::Generic::List_1<K>>);
            static fn AddRange<T>(arr: __il::Gc<__il::Il2CppArray<T>>, val: __il::Gc<__il::Il2CppArray<T>>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn AllIndexesOf<T>(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, lambda: __il::Gc<crate::System::Func_2<T, bool>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            static fn Concat<T>(x: __il::Gc<__il::Il2CppArray<T>>, y: __il::Gc<__il::Il2CppArray<T>>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn ContainsMatch_ByRefMut_ByRefMut1<T>(a: __il::Gc<__il::Il2CppArray<T>>, b: __il::Gc<__il::Il2CppArray<T>>, index_a: __il::ByRefMut<i32>, index_b: __il::ByRefMut<i32>) -> bool = "ContainsMatch";
            static fn ContainsMatch_Il2CppArray_Il2CppArray0<T>(a: __il::Gc<__il::Il2CppArray<T>>, b: __il::Gc<__il::Il2CppArray<T>>) -> bool = "ContainsMatch";
            static fn DistinctBy<TSource, TKey>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn Fill_Func_2_i32_0<T>(ctor: __il::Gc<crate::System::Func_2<i32, T>>, length: i32) -> __il::Gc<crate::System::Collections::Generic::List_1<T>> = "Fill";
            static fn Fill_T_i32_1<T>(val: T, length: i32) -> __il::Gc<__il::Il2CppArray<T>> = "Fill";
            static fn Fill_i32_Func_2_2<T>(count: i32, ctor: __il::Gc<crate::System::Func_2<i32, T>>) -> __il::Gc<__il::Il2CppArray<T>> = "Fill";
            static fn IndexOf<T>(InList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<T>>>>, InValue: T) -> i32;
            static fn NearestIndexPriorToValue<T>(sorted_list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, value: T) -> i32;
            static fn RemoveAt_IList_1_IEnumerable_1_1<T>(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) -> __il::Gc<__il::Il2CppArray<T>> = "RemoveAt";
            static fn RemoveAt_Il2CppArray_i32_0<T>(arr: __il::Gc<__il::Il2CppArray<T>>, index: i32) -> __il::Gc<__il::Il2CppArray<T>> = "RemoveAt";
            static fn Remove_IEnumerable_1_1<T>(arr: __il::Gc<__il::Il2CppArray<T>>, val: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<__il::Il2CppArray<T>> = "Remove";
            static fn Remove_T0<T>(arr: __il::Gc<__il::Il2CppArray<T>>, val: T) -> __il::Gc<__il::Il2CppArray<T>> = "Remove";
            static fn SortedRemoveAt<T>(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, sorted: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn ToString_Dictionary_2_0<TKey, TValue>(dict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_IEnumerable_1_Il2CppString1<T>(arr: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, separator: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ValuesWithIndexes_Il2CppArray_Il2CppArray0<T>(arr: __il::Gc<__il::Il2CppArray<T>>, indexes: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<T>> = "ValuesWithIndexes";
            static fn ValuesWithIndexes_List_1_IList_1_1<T>(arr: __il::Gc<crate::System::Collections::Generic::List_1<T>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> __il::Gc<crate::System::Collections::Generic::List_1<T>> = "ValuesWithIndexes";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ArrayUtility+SearchRange")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ArrayUtility/SearchRange", feature = "UnityEngine+ProBuilder+ArrayUtility+SearchRange")]
    struct ArrayUtility_SearchRange {
        fields {
            pub begin: i32,
            pub end: i32,
        }
        methods {
            inst fn Center() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn Valid() -> bool;
            inst fn _ctor(begin: i32, end: i32) = ".ctor";
        }
    }
}
