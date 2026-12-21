use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryFromBinder4Extensions")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryFromBinder4Extensions", feature = "Zenject+FactoryFromBinder4Extensions")]
    class FactoryFromBinder4Extensions: __il::Il2CppObject {
        methods {
            static fn FromIFactory<TParam1, TParam2, TParam3, TParam4, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>>, factoryBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::ConcreteBinderGeneric_1<__il::Gc<crate::Zenject::IFactory_5<TParam1, TParam2, TParam3, TParam4, TContract>>>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder>;
            static fn FromMonoPoolableMemoryPool_Action_1_1<TParam1, TParam2, TParam3, TParam4, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>>, poolBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromMonoPoolableMemoryPool";
            static fn FromMonoPoolableMemoryPool_FactoryFromBinder_5_0<TParam1, TParam2, TParam3, TParam4, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromMonoPoolableMemoryPool";
            static fn FromPoolableMemoryPool_Action_1_1<TParam1, TParam2, TParam3, TParam4, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>>, poolBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
            static fn FromPoolableMemoryPool_Action_1_3<TParam1, TParam2, TParam3, TParam4, TContract, TMemoryPool>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>>, poolBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
            static fn FromPoolableMemoryPool_FactoryFromBinder_5_0<TParam1, TParam2, TParam3, TParam4, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
            static fn FromPoolableMemoryPool_FactoryFromBinder_5_2<TParam1, TParam2, TParam3, TParam4, TContract, TMemoryPool>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
        }
    }
}
