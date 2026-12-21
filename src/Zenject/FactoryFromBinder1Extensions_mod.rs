use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryFromBinder1Extensions")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryFromBinder1Extensions", feature = "Zenject+FactoryFromBinder1Extensions")]
    class FactoryFromBinder1Extensions: __il::Il2CppObject {
        methods {
            static fn FromIFactory<TParam1, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_2<TParam1, TContract>>, factoryBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::ConcreteBinderGeneric_1<__il::Gc<crate::Zenject::IFactory_2<TParam1, TContract>>>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder>;
            static fn FromMonoPoolableMemoryPool_Action_1_1<TParam1, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_2<TParam1, TContract>>, poolBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromMonoPoolableMemoryPool";
            static fn FromMonoPoolableMemoryPool_FactoryFromBinder_2_0<TParam1, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_2<TParam1, TContract>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromMonoPoolableMemoryPool";
            static fn FromPoolableMemoryPool_Action_1_1<TParam1, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_2<TParam1, TContract>>, poolBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
            static fn FromPoolableMemoryPool_Action_1_3<TParam1, TContract, TMemoryPool>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_2<TParam1, TContract>>, poolBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::MemoryPoolInitialSizeMaxSizeBinder_1<TContract>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
            static fn FromPoolableMemoryPool_FactoryFromBinder_2_0<TParam1, TContract>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_2<TParam1, TContract>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
            static fn FromPoolableMemoryPool_FactoryFromBinder_2_2<TParam1, TContract, TMemoryPool>(fromBinder: __il::Gc<crate::Zenject::FactoryFromBinder_2<TParam1, TContract>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder> = "FromPoolableMemoryPool";
        }
    }
}
