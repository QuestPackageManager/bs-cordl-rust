use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MoveInDirectionEffect")]
cordl_type! {
    #[il2cpp("", "MoveInDirectionEffect", feature = "MoveInDirectionEffect")]
    class MoveInDirectionEffect: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _moveOrigin: crate::UnityEngine::Vector3,
            pub _moveScale: f32,
            pub _startPosition: crate::UnityEngine::Vector3,
            pub _moveDirection: crate::UnityEngine::Vector3,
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
