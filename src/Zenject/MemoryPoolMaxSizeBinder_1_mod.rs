use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MemoryPoolMaxSizeBinder_1")]
cordl_type! {
    #[il2cpp("Zenject", "MemoryPoolMaxSizeBinder`1", feature = "Zenject+MemoryPoolMaxSizeBinder_1")]
    class MemoryPoolMaxSizeBinder_1<TContract>: crate::Zenject::MemoryPoolExpandBinder_1<TContract> {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, poolBindInfo: __il::Gc<crate::Zenject::MemoryPoolBindInfo>);
            inst fn WithMaxSize(_cordl_size: i32) -> __il::Gc<crate::Zenject::MemoryPoolExpandBinder_1<TContract>>;
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, poolBindInfo: __il::Gc<crate::Zenject::MemoryPoolBindInfo>) = ".ctor";
        }
    }
}
