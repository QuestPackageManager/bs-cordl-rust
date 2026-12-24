use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatLocalScaleEffect")]
cordl_type! {
    #[il2cpp("", "FloatLocalScaleEffect", feature = "FloatLocalScaleEffect")]
    class FloatLocalScaleEffect: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _transforms: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _valueBounds: crate::UnityEngine::Vector2,
            pub _startScale: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn Awake();
            inst fn Move(value: f32);
            ctor fn New();
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
