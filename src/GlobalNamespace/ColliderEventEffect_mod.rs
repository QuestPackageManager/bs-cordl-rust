use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColliderEventEffect")]
cordl_type! {
    #[il2cpp("", "ColliderEventEffect", feature = "ColliderEventEffect")]
    class ColliderEventEffect: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _effectCollider: __il::Gc<crate::UnityEngine::Collider>,
            pub _value: f32,
            pub _environmentCollisionRepository: __il::Gc<crate::GlobalNamespace::EnvironmentCollisionRepository>,
        }
        methods {
            ctor fn New();
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            inst fn Start();
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_effectCollider() -> __il::Gc<crate::UnityEngine::Collider>;
            inst fn get_value() -> f32;
        }
    }
}
