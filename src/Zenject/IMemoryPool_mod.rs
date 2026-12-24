use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IMemoryPool")]
cordl_type! {
    #[il2cpp("Zenject", "IMemoryPool", feature = "Zenject+IMemoryPool")]
    interface IMemoryPool, contract = IMemoryPool_Methods {
        methods {
            virtual(5) fn Clear();
            virtual(8) fn Despawn(obj: __il::Gc<__il::Il2CppObject>);
            virtual(6) fn ExpandBy(numToAdd: i32);
            virtual(4) fn Resize(desiredPoolSize: i32);
            virtual(7) fn ShrinkBy(numToRemove: i32);
            virtual(3) fn get_ItemType() -> __il::Gc<crate::System::Type>;
            virtual(1) fn get_NumActive() -> i32;
            virtual(2) fn get_NumInactive() -> i32;
            virtual(0) fn get_NumTotal() -> i32;
        }
    }
}
