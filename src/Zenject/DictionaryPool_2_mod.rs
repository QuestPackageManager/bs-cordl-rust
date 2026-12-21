use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+DictionaryPool_2")]
cordl_type! {
    #[il2cpp("Zenject", "DictionaryPool`2", feature = "Zenject+DictionaryPool_2")]
    class DictionaryPool_2<TKey, TValue>: crate::Zenject::StaticMemoryPool_1<__il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>> {
        methods {
            ctor fn New();
            static fn OnDespawned(items: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>);
            static fn OnSpawned(items: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>);
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> __il::Gc<crate::Zenject::DictionaryPool_2<TKey, TValue>>;
        }
    }
}
