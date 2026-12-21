use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+TransformScopeConcreteIdArgConditionCopyNonLazyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "TransformScopeConcreteIdArgConditionCopyNonLazyBinder", feature = "Zenject+TransformScopeConcreteIdArgConditionCopyNonLazyBinder")]
    class TransformScopeConcreteIdArgConditionCopyNonLazyBinder: crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder {
        fields {
            pub _GameObjectInfo_k__BackingField: __il::Gc<crate::Zenject::GameObjectCreationParameters>,
        }
        methods {
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>, gameObjectInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>);
            inst fn UnderTransformGroup(transformGroupname: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn UnderTransform_Func_2_1(parentGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::UnityEngine::Transform>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "UnderTransform";
            inst fn UnderTransform_Transform0(parent: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "UnderTransform";
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>, gameObjectInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) = ".ctor";
            inst fn get_GameObjectInfo() -> __il::Gc<crate::Zenject::GameObjectCreationParameters>;
            inst fn set_GameObjectInfo(value: __il::Gc<crate::Zenject::GameObjectCreationParameters>);
        }
    }
}
