use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactorySubContainerBinderWithParams_1")]
cordl_type! {
    #[il2cpp("Zenject", "FactorySubContainerBinderWithParams`1", feature = "Zenject+FactorySubContainerBinderWithParams_1")]
    class FactorySubContainerBinderWithParams_1<TContract>: crate::Zenject::FactorySubContainerBinderBase_1<TContract> {
        methods {
            inst fn ByNewContextPrefabResource_Il2CppString0<TInstaller>(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewContextPrefabResource";
            inst fn ByNewContextPrefabResource_Type_Il2CppString1(installerType: __il::Gc<crate::System::Type>, resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewContextPrefabResource";
            inst fn ByNewContextPrefab_Object0<TInstaller>(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewContextPrefab";
            inst fn ByNewContextPrefab_Type_Object1(installerType: __il::Gc<crate::System::Type>, prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewContextPrefab";
            inst fn ByNewPrefabResource_Il2CppString0<TInstaller>(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewPrefabResource";
            inst fn ByNewPrefabResource_Type_Il2CppString1(installerType: __il::Gc<crate::System::Type>, resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewPrefabResource";
            inst fn ByNewPrefab_Object1<TInstaller>(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewPrefab";
            inst fn ByNewPrefab_Type_Object0(installerType: __il::Gc<crate::System::Type>, prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewPrefab";
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, subIdentifier: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, subIdentifier: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
