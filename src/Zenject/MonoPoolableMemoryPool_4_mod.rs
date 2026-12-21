use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MonoPoolableMemoryPool_4")]
cordl_type! {
    #[il2cpp("Zenject", "MonoPoolableMemoryPool`4", feature = "Zenject+MonoPoolableMemoryPool_4")]
    class MonoPoolableMemoryPool_4<TParam1, TParam2, TParam3, TValue>: crate::Zenject::MemoryPool_4<TParam1, TParam2, TParam3, TValue> {
        fields {
            pub _originalParent: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            ctor fn New();
            virtual(18) fn OnCreated(item: TValue);
            virtual(16) fn OnDespawned(item: TValue);
            virtual(19) fn OnDestroyed(item: TValue);
            virtual(23) fn Reinitialize(p1: TParam1, p2: TParam2, p3: TParam3, item: TValue);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
