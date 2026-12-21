use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModestTree+MiscExtensions")]
cordl_type! {
    #[il2cpp("ModestTree", "MiscExtensions", feature = "ModestTree+MiscExtensions")]
    class MiscExtensions: __il::Il2CppObject {
        methods {
            static fn AllocFreeAddRange<T>(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, items: __il::Gc<crate::System::Collections::Generic::IList_1<T>>);
            static fn Fmt(s: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString>;
            static fn GetValueAndRemove<TKey, TVal>(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TVal>>, key: TKey) -> TVal;
            static fn IndexOf<T>(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, item: T) -> i32;
            static fn Join(values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>, separator: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn RemoveWithConfirm_HashSet_1_T3<T>(set: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>, item: T) = "RemoveWithConfirm";
            static fn RemoveWithConfirm_IDictionary_2_TKey2<TKey, TVal>(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TVal>>, key: TKey) = "RemoveWithConfirm";
            static fn RemoveWithConfirm_IList_1_T0<T>(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, item: T) = "RemoveWithConfirm";
            static fn RemoveWithConfirm_LinkedList_1_T1<T>(list: __il::Gc<crate::System::Collections::Generic::LinkedList_1<T>>, item: T) = "RemoveWithConfirm";
        }
    }
}
