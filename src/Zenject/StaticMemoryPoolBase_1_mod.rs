use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+StaticMemoryPoolBase_1")]
cordl_type! {
    #[il2cpp("Zenject", "StaticMemoryPoolBase`1", feature = "Zenject+StaticMemoryPoolBase_1")]
    class StaticMemoryPoolBase_1<TValue>: crate::Zenject::StaticMemoryPoolBaseBase_1<TValue>, contract = StaticMemoryPoolBase_1_Methods {
        methods {
            virtual(15) fn Alloc() -> TValue;
            ctor fn New(onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>);
            inst fn _ctor(onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>) = ".ctor";
        }
    }
}
