use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+IDictionary_2")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "IDictionary`2", feature = "System+Collections+Generic+IDictionary_2")]
    interface IDictionary_2<TKey, TValue>, contract = IDictionary_2_Methods {
        implements {
            crate::System::Collections::Generic::ICollection_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(5) fn Add(key: TKey, value: TValue);
            virtual(4) fn ContainsKey(key: TKey) -> bool;
            virtual(6) fn Remove(key: TKey) -> bool;
            virtual(7) fn TryGetValue(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            virtual(0) fn get_Item(key: TKey) -> TValue;
            virtual(2) fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TKey>>;
            virtual(3) fn get_Values() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TValue>>;
            virtual(1) fn set_Item(key: TKey, value: TValue);
        }
    }
}
