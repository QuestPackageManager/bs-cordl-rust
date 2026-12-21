use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+HybridReferenceDictionary_2")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "HybridReferenceDictionary`2", feature = "System+Linq+Expressions+Interpreter+HybridReferenceDictionary_2")]
    class HybridReferenceDictionary_2<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub _keysAndValues: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>,
            pub _dict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>,
        }
        methods {
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>;
            inst fn GetEnumeratorWorker() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>;
            ctor fn New();
            inst fn Remove(key: TKey);
            inst fn TryGetValue(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Item(key: TKey) -> TValue;
            inst fn set_Item(key: TKey, value: TValue);
        }
    }
}
