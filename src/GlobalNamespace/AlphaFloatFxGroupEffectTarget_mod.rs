use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AlphaFloatFxGroupEffectTarget")]
cordl_type! {
    #[il2cpp("", "AlphaFloatFxGroupEffectTarget", feature = "AlphaFloatFxGroupEffectTarget")]
    class AlphaFloatFxGroupEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _staticColor: crate::UnityEngine::Color,
            pub _property: __il::Gc<__il::Il2CppString>,
            pub _materialPropertyBlockControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>>>,
            pub _propertyId: i32,
            pub _isInitialized: bool,
        }
        methods {
            inst fn Awake();
            inst fn InitIfNeeded();
            ctor fn New();
            inst fn SetColor(color: crate::UnityEngine::Color);
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
