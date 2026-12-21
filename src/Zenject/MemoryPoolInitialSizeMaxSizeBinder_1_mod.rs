use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MemoryPoolInitialSizeMaxSizeBinder_1")]
cordl_type! {
    #[il2cpp("Zenject", "MemoryPoolInitialSizeMaxSizeBinder`1", feature = "Zenject+MemoryPoolInitialSizeMaxSizeBinder_1")]
    class MemoryPoolInitialSizeMaxSizeBinder_1<TContract>: crate::Zenject::MemoryPoolMaxSizeBinder_1<TContract> {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, poolBindInfo: __il::Gc<crate::Zenject::MemoryPoolBindInfo>);
            inst fn WithFixedSize(_cordl_size: i32) -> __il::Gc<crate::Zenject::FactoryArgumentsToChoiceBinder_1<TContract>>;
            inst fn WithInitialSize(_cordl_size: i32) -> __il::Gc<crate::Zenject::MemoryPoolMaxSizeBinder_1<TContract>>;
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, poolBindInfo: __il::Gc<crate::Zenject::MemoryPoolBindInfo>) = ".ctor";
        }
    }
}
