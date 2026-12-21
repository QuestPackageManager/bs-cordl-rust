use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MonoMemoryPool_2")]
cordl_type! {
    #[il2cpp("Zenject", "MonoMemoryPool`2", feature = "Zenject+MonoMemoryPool_2")]
    class MonoMemoryPool_2<TParam1, TValue>: crate::Zenject::MemoryPool_2<TParam1, TValue> {
        fields {
            pub _originalParent: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            ctor fn New();
            virtual(18) fn OnCreated(item: TValue);
            virtual(16) fn OnDespawned(item: TValue);
            virtual(19) fn OnDestroyed(item: TValue);
            virtual(17) fn OnSpawned(item: TValue);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
