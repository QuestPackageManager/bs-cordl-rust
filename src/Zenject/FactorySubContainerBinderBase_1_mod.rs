use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactorySubContainerBinderBase_1")]
cordl_type! {
    #[il2cpp("Zenject", "FactorySubContainerBinderBase`1", feature = "Zenject+FactorySubContainerBinderBase_1")]
    class FactorySubContainerBinderBase_1<TContract>: __il::Il2CppObject {
        fields {
            pub _BindContainer_k__BackingField: __il::Gc<crate::Zenject::DiContainer>,
            pub _FactoryBindInfo_k__BackingField: __il::Gc<crate::Zenject::FactoryBindInfo>,
            pub _BindInfo_k__BackingField: __il::Gc<crate::Zenject::BindInfo>,
            pub _SubIdentifier_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn ByInstaller_0<TInstaller>() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByInstaller";
            inst fn ByInstaller_Type1(installerType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByInstaller";
            inst fn ByNewGameObjectInstaller_0<TInstaller>() -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewGameObjectInstaller";
            inst fn ByNewGameObjectInstaller_Type1(installerType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewGameObjectInstaller";
            inst fn ByNewPrefabInstaller_Object0<TInstaller>(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewPrefabInstaller";
            inst fn ByNewPrefabInstaller_Type1(prefab: __il::Gc<crate::UnityEngine::Object>, installerType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewPrefabInstaller";
            inst fn ByNewPrefabResourceInstaller_Il2CppString0<TInstaller>(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewPrefabResourceInstaller";
            inst fn ByNewPrefabResourceInstaller_Type1(resourcePath: __il::Gc<__il::Il2CppString>, installerType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewPrefabResourceInstaller";
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, subIdentifier: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, subIdentifier: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_BindContainer() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn get_BindInfo() -> __il::Gc<crate::Zenject::BindInfo>;
            inst fn get_ContractType() -> __il::Gc<crate::System::Type>;
            inst fn get_FactoryBindInfo() -> __il::Gc<crate::Zenject::FactoryBindInfo>;
            inst fn get_ProviderFunc() -> __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::Zenject::IProvider>>>;
            inst fn get_SubIdentifier() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_BindContainer(value: __il::Gc<crate::Zenject::DiContainer>);
            inst fn set_BindInfo(value: __il::Gc<crate::Zenject::BindInfo>);
            inst fn set_FactoryBindInfo(value: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn set_ProviderFunc(value: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::Zenject::IProvider>>>);
            inst fn set_SubIdentifier(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
