use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactorySubContainerBinder_4")]
cordl_type! {
    #[il2cpp("Zenject", "FactorySubContainerBinder`4", feature = "Zenject+FactorySubContainerBinder_4")]
    class FactorySubContainerBinder_4<TParam1, TParam2, TParam3, TContract>: crate::Zenject::FactorySubContainerBinderWithParams_1<TContract> {
        methods {
            inst fn ByMethod(installerMethod: __il::Gc<crate::System::Action_4<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewGameObjectMethod(installerMethod: __il::Gc<crate::System::Action_4<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3>>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewPrefabMethod(prefab: __il::Gc<crate::UnityEngine::Object>, installerMethod: __il::Gc<crate::System::Action_4<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3>>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewPrefabResourceMethod(resourcePath: __il::Gc<__il::Il2CppString>, installerMethod: __il::Gc<crate::System::Action_4<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3>>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, subIdentifier: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, subIdentifier: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
