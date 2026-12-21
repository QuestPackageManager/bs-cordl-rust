use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryFromBinder0Extensions")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryFromBinder0Extensions", feature = "Zenject+FactoryFromBinder0Extensions")]
    class FactoryFromBinder0Extensions: __il::Il2CppObject {
        methods {
            static fn FromIFactory<TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_1<TContract>>, factoryBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::ConcreteBinderGeneric_1<__il::Gc<crate::Zenject::IFactory_1<TContract>>>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder>;
            static fn FromMonoPoolableMemoryPool_Action_1_1<TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_1<TContract>>, poolBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromMonoPoolableMemoryPool";
            static fn FromMonoPoolableMemoryPool_FactoryFromBinder_1_0<TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_1<TContract>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromMonoPoolableMemoryPool";
            static fn FromPoolableMemoryPool_Action_1_0<TContract, TMemoryPool>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_1<TContract>>, poolBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
            static fn FromPoolableMemoryPool_Action_1_2<TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_1<TContract>>, poolBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
            static fn FromPoolableMemoryPool_FactoryFromBinder_1_1<TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_1<TContract>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
            static fn FromPoolableMemoryPool_FactoryFromBinder_1_3<TContract, TMemoryPool>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_1<TContract>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
        }
    }
}
