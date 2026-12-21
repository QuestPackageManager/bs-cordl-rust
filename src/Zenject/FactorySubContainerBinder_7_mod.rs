use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactorySubContainerBinder_7")]
cordl_type! {
    #[il2cpp("Zenject", "FactorySubContainerBinder`7", feature = "Zenject+FactorySubContainerBinder_7")]
    class FactorySubContainerBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>: crate::Zenject::FactorySubContainerBinderWithParams_1<TContract> {
        methods {
            inst fn ByMethod(installerMethod: __il::Gc<crate::System::Action_7<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewGameObjectMethod(installerMethod: __il::Gc<crate::System::Action_7<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewPrefabMethod(prefab: __il::Gc<crate::UnityEngine::Object>, installerMethod: __il::Gc<crate::System::Action_7<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewPrefabResourceMethod(resourcePath: __il::Gc<__il::Il2CppString>, installerMethod: __il::Gc<crate::System::Action_7<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, subIdentifier: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, subIdentifier: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
