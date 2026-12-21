use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerBinder")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerBinder", feature = "Zenject+SubContainerBinder")]
    class SubContainerBinder: __il::Il2CppObject {
        fields {
            pub _bindInfo: __il::Gc<crate::Zenject::BindInfo>,
            pub _bindStatement: __il::Gc<crate::Zenject::BindStatement>,
            pub _subIdentifier: __il::Gc<__il::Il2CppObject>,
            pub _resolveAll: bool,
        }
        methods {
            inst fn ByInstaller_0<TInstaller>() -> __il::Gc<crate::Zenject::WithKernelDefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByInstaller";
            inst fn ByInstaller_Type1(installerType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::WithKernelDefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByInstaller";
            inst fn ByInstance(subContainer: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByInstanceGetter(subContainerGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByMethod(installerMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::Zenject::WithKernelDefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewContextPrefab(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewContextPrefabResource(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewGameObjectInstaller_0<TInstaller>() -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewGameObjectInstaller";
            inst fn ByNewGameObjectInstaller_Type1(installerType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewGameObjectInstaller";
            inst fn ByNewGameObjectMethod(installerMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewPrefab(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewPrefabInstaller_Object0<TInstaller>(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewPrefabInstaller";
            inst fn ByNewPrefabInstaller_Type1(prefab: __il::Gc<crate::UnityEngine::Object>, installerType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewPrefabInstaller";
            inst fn ByNewPrefabMethod(prefab: __il::Gc<crate::UnityEngine::Object>, installerMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewPrefabResource(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn ByNewPrefabResourceInstaller_Il2CppString0<TInstaller>(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewPrefabResourceInstaller";
            inst fn ByNewPrefabResourceInstaller_Type1(resourcePath: __il::Gc<__il::Il2CppString>, installerType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "ByNewPrefabResourceInstaller";
            inst fn ByNewPrefabResourceMethod(resourcePath: __il::Gc<__il::Il2CppString>, installerMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>, subIdentifier: __il::Gc<__il::Il2CppObject>, resolveAll: bool);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>, subIdentifier: __il::Gc<__il::Il2CppObject>, resolveAll: bool) = ".ctor";
            inst fn set_SubFinalizer(value: __il::Gc<crate::Zenject::IBindingFinalizer>);
        }
    }
}
