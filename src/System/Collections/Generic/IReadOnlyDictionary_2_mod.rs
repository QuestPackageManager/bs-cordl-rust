use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+IReadOnlyDictionary_2")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "IReadOnlyDictionary`2", feature = "System+Collections+Generic+IReadOnlyDictionary_2")]
    interface IReadOnlyDictionary_2<TKey, TValue>, contract = IReadOnlyDictionary_2_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(0) fn ContainsKey(key: TKey) -> bool;
            virtual(1) fn TryGetValue(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            virtual(2) fn get_Item(key: TKey) -> TValue;
            virtual(3) fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TKey>>;
            virtual(4) fn get_Values() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>;
        }
    }
}
