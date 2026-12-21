use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MonoPoolableMemoryPool_9")]
cordl_type! {
    #[il2cpp("Zenject", "MonoPoolableMemoryPool`9", feature = "Zenject+MonoPoolableMemoryPool_9")]
    class MonoPoolableMemoryPool_9<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TValue>: crate::Zenject::MemoryPool_9<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TValue> {
        fields {
            pub _originalParent: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            ctor fn New();
            virtual(18) fn OnCreated(item: TValue);
            virtual(16) fn OnDespawned(item: TValue);
            virtual(19) fn OnDestroyed(item: TValue);
            virtual(23) fn Reinitialize(p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5, p6: TParam6, p7: TParam7, p8: TParam8, item: TValue);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
