use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ReferenceCountingCache_2")]
cordl_type! {
    #[il2cpp("", "ReferenceCountingCache`2", feature = "ReferenceCountingCache_2")]
    class ReferenceCountingCache_2<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IReferenceCountingCache_2<TKey, TValue>,
        }
        fields {
            pub _items: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>,
            pub _referencesCount: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, i32>>,
        }
        methods {
            inst fn AddReference(key: TKey) -> i32;
            inst fn GetReferenceCount(key: TKey) -> i32;
            inst fn Insert(key: TKey, item: TValue) -> i32;
            static fn LogError(message: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn RemoveReference(key: TKey) -> i32;
            inst fn TryGet(key: TKey, result: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_values() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>;
        }
    }
}
