use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactorySubContainerBinder_1")]
cordl_type! {
    #[il2cpp("Zenject", "FactorySubContainerBinder`1", feature = "Zenject+FactorySubContainerBinder_1")]
    class FactorySubContainerBinder_1<TContract>: crate::Zenject::FactorySubContainerBinderBase_1<TContract> {
        methods {
            inst fn ByMethod(installerMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewContextPrefab(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewContextPrefabResource(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewGameObjectMethod(installerMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewPrefab(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewPrefabMethod(prefab: __il::Gc<crate::UnityEngine::Object>, installerMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewPrefabResource(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewPrefabResourceMethod(resourcePath: __il::Gc<__il::Il2CppString>, installerMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, subIdentifier: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, subIdentifier: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
