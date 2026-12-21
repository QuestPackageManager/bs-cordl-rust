use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+DisposeBlock")]
cordl_type! {
    #[il2cpp("Zenject", "DisposeBlock", feature = "Zenject+DisposeBlock")]
    class DisposeBlock: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _disposables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::IDisposable>>>,
            pub _objectPoolPairs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::DisposeBlock_SpawnedObjectPoolPair>>,
        }
        types {
            #[cfg(feature = "Zenject+DisposeBlock+SpawnedObjectPoolPair")]
            pub SpawnedObjectPoolPair = crate::Zenject::DisposeBlock_SpawnedObjectPoolPair;
        }
        methods {
            inst fn Add(disposable: __il::Gc<crate::System::IDisposable>);
            inst fn AddRange<T>(disposables: __il::Gc<crate::System::Collections::Generic::IList_1<T>>);
            inst fn Dispose();
            inst fn LazyInitializeDisposableList();
            ctor fn New();
            static fn NoDomainReloadInit();
            static fn OnDespawned(that: __il::Gc<crate::Zenject::DisposeBlock>);
            static fn OnSpawned(that: __il::Gc<crate::Zenject::DisposeBlock>);
            inst fn Remove(disposable: __il::Gc<crate::System::IDisposable>);
            inst fn SpawnList_1<T>() -> __il::Gc<crate::System::Collections::Generic::List_1<T>> = "SpawnList";
            inst fn SpawnList_IEnumerable_1_0<T>(elements: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<crate::System::Collections::Generic::List_1<T>> = "SpawnList";
            static fn Spawn_8() -> __il::Gc<crate::Zenject::DisposeBlock> = "Spawn";
            inst fn Spawn_IMemoryPool_1_0<T>(pool: __il::Gc<crate::Zenject::IMemoryPool_1<T>>) -> T = "Spawn";
            inst fn Spawn_IMemoryPool_2_TParam1_1<TValue, TParam1>(pool: __il::Gc<crate::Zenject::IMemoryPool_2<TParam1, TValue>>, p1: TParam1) -> TValue = "Spawn";
            inst fn Spawn_IMemoryPool_3_TParam1_TParam2_2<TValue, TParam1, TParam2>(pool: __il::Gc<crate::Zenject::IMemoryPool_3<TParam1, TParam2, TValue>>, p1: TParam1, p2: TParam2) -> TValue = "Spawn";
            inst fn Spawn_IMemoryPool_4_TParam1_TParam2_TParam3_3<TValue, TParam1, TParam2, TParam3>(pool: __il::Gc<crate::Zenject::IMemoryPool_4<TParam1, TParam2, TParam3, TValue>>, p1: TParam1, p2: TParam2, p3: TParam3) -> TValue = "Spawn";
            inst fn Spawn_IMemoryPool_5_TParam1_TParam2_TParam3_TParam4_4<TValue, TParam1, TParam2, TParam3, TParam4>(pool: __il::Gc<crate::Zenject::IMemoryPool_5<TParam1, TParam2, TParam3, TParam4, TValue>>, p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4) -> TValue = "Spawn";
            inst fn Spawn_IMemoryPool_6_TParam1_TParam2_TParam3_TParam4_TParam5_5<TValue, TParam1, TParam2, TParam3, TParam4, TParam5>(pool: __il::Gc<crate::Zenject::IMemoryPool_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>>, p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5) -> TValue = "Spawn";
            inst fn Spawn_IMemoryPool_7_TParam1_TParam2_TParam3_TParam4_TParam5_TParam6_6<TValue, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>(pool: __il::Gc<crate::Zenject::IMemoryPool_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TValue>>, p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5, p6: TParam6) -> TValue = "Spawn";
            inst fn Spawn_IMemoryPool_8_TParam1_TParam2_TParam3_TParam4_TParam5_TParam6_TParam7_7<TValue, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7>(pool: __il::Gc<crate::Zenject::IMemoryPool_8<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TValue>>, p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5, p6: TParam6, p7: TParam7) -> TValue = "Spawn";
            inst fn StoreSpawnedObject<T>(obj: T, pool: __il::Gc<crate::Zenject::IDespawnableMemoryPool_1<T>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+DisposeBlock+SpawnedObjectPoolPair")]
cordl_type! {
    #[il2cpp("Zenject", "DisposeBlock/SpawnedObjectPoolPair", feature = "Zenject+DisposeBlock+SpawnedObjectPoolPair")]
    struct DisposeBlock_SpawnedObjectPoolPair {
        fields {
            pub Pool: __il::Gc<crate::Zenject::IMemoryPool>,
            pub Object: __il::Gc<__il::Il2CppObject>,
        }
    }
}
