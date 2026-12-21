use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryFromBinder2Extensions")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryFromBinder2Extensions", feature = "Zenject+FactoryFromBinder2Extensions")]
    class FactoryFromBinder2Extensions: __il::Il2CppObject {
        methods {
            static fn FromIFactory<TParam1, TParam2, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_3<TParam1, TParam2, TContract>>, factoryBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::ConcreteBinderGeneric_1<__il::Gc<crate::Zenject::IFactory_3<TParam1, TParam2, TContract>>>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder>;
            static fn FromMonoPoolableMemoryPool_Action_1_1<TParam1, TParam2, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_3<TParam1, TParam2, TContract>>, poolBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromMonoPoolableMemoryPool";
            static fn FromMonoPoolableMemoryPool_FactoryFromBinder_3_0<TParam1, TParam2, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_3<TParam1, TParam2, TContract>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromMonoPoolableMemoryPool";
            static fn FromPoolableMemoryPool_Action_1_1<TParam1, TParam2, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_3<TParam1, TParam2, TContract>>, poolBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
            static fn FromPoolableMemoryPool_Action_1_3<TParam1, TParam2, TContract, TMemoryPool>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_3<TParam1, TParam2, TContract>>, poolBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
            static fn FromPoolableMemoryPool_FactoryFromBinder_3_0<TParam1, TParam2, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_3<TParam1, TParam2, TContract>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
            static fn FromPoolableMemoryPool_FactoryFromBinder_3_2<TParam1, TParam2, TContract, TMemoryPool>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_3<TParam1, TParam2, TContract>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
        }
    }
}
