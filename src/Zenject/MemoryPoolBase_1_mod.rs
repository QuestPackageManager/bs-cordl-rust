use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MemoryPoolBase_1")]
cordl_type! {
    #[il2cpp("Zenject", "MemoryPoolBase`1", feature = "Zenject+MemoryPoolBase_1")]
    class MemoryPoolBase_1<TContract>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IMemoryPool,
            crate::Zenject::IValidatable,
        }
        fields {
            pub _inactiveItems: __il::Gc<crate::System::Collections::Generic::Stack_1<TContract>>,
            pub _factory: __il::Gc<crate::Zenject::IFactory_1<TContract>>,
            pub _settings: __il::Gc<crate::Zenject::MemoryPoolSettings>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _activeCount: i32,
        }
        methods {
            inst fn AllocNew() -> TContract;
            inst fn Clear();
            inst fn Construct(factory: __il::Gc<crate::Zenject::IFactory_1<TContract>>, container: __il::Gc<crate::Zenject::DiContainer>, settings: __il::Gc<crate::Zenject::MemoryPoolSettings>);
            inst fn Despawn(item: TContract);
            inst fn Dispose();
            inst fn ExpandBy(numToAdd: i32);
            inst fn ExpandPool();
            inst fn GetInternal() -> TContract;
            ctor fn New();
            virtual(18) fn OnCreated(item: TContract);
            virtual(16) fn OnDespawned(item: TContract);
            virtual(19) fn OnDestroyed(item: TContract);
            virtual(17) fn OnSpawned(item: TContract);
            inst fn Resize(desiredPoolSize: i32);
            inst fn ShrinkBy(numToRemove: i32);
            inst fn Zenject_IMemoryPool_Despawn(item: __il::Gc<__il::Il2CppObject>) = "Zenject.IMemoryPool.Despawn";
            inst fn Zenject_IValidatable_Validate() = "Zenject.IValidatable.Validate";
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenInjectMethod0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn get_InactiveItems() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TContract>>;
            inst fn get_ItemType() -> __il::Gc<crate::System::Type>;
            inst fn get_NumActive() -> i32;
            inst fn get_NumInactive() -> i32;
            inst fn get_NumTotal() -> i32;
        }
    }
}
