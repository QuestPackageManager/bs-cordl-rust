use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ArrayPool_1")]
cordl_type! {
    #[il2cpp("Zenject", "ArrayPool`1", feature = "Zenject+ArrayPool_1")]
    class ArrayPool_1<T>: crate::Zenject::StaticMemoryPoolBaseBase_1<__il::Gc<__il::Il2CppArray<T>>>, fields_at = 0x24 {
        fields {
            pub _length: i32,
        }
        methods {
            virtual(15) fn Alloc() -> __il::Gc<__il::Il2CppArray<T>>;
            static fn GetPool(length: i32) -> __il::Gc<crate::Zenject::ArrayPool_1<T>>;
            ctor fn New(length: i32);
            static fn OnDespawned(arr: __il::Gc<__il::Il2CppArray<T>>);
            inst fn Spawn() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn _ctor(length: i32) = ".ctor";
        }
    }
}
