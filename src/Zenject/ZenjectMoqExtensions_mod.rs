use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ZenjectMoqExtensions")]
cordl_type! {
    #[il2cpp("Zenject", "ZenjectMoqExtensions", feature = "Zenject+ZenjectMoqExtensions")]
    class ZenjectMoqExtensions: __il::Il2CppObject {
        methods {
            static fn FromMock_FactoryFromBinder_1_1<TContract>(binder: __il::Gc<crate::Zenject::FactoryFromBinder_1<TContract>>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder> = "FromMock";
            static fn FromMock_FromBinderGeneric_1_0<TContract>(binder: __il::Gc<crate::Zenject::FromBinderGeneric_1<TContract>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromMock";
        }
    }
}
