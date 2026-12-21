use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder", feature = "Zenject+NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder")]
    class NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder: crate::Zenject::TransformScopeConcreteIdArgConditionCopyNonLazyBinder {
        methods {
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>, gameObjectInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>);
            inst fn WithGameObjectName(gameObjectName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::TransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>, gameObjectInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) = ".ctor";
        }
    }
}
