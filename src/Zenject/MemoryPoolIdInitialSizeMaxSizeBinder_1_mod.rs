use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MemoryPoolIdInitialSizeMaxSizeBinder_1")]
cordl_type! {
    #[il2cpp("Zenject", "MemoryPoolIdInitialSizeMaxSizeBinder`1", feature = "Zenject+MemoryPoolIdInitialSizeMaxSizeBinder_1")]
    class MemoryPoolIdInitialSizeMaxSizeBinder_1<TContract>: crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract> {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, poolBindInfo: __il::Gc<crate::Zenject::MemoryPoolBindInfo>);
            inst fn WithId(identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>;
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, poolBindInfo: __il::Gc<crate::Zenject::MemoryPoolBindInfo>) = ".ctor";
        }
    }
}
