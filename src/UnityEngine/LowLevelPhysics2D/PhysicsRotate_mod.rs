use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsRotate")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsRotate", feature = "UnityEngine+LowLevelPhysics2D+PhysicsRotate")]
    struct PhysicsRotate {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub direction: crate::UnityEngine::Vector2,
        }
        methods {
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Vector2_1(direction: crate::UnityEngine::Vector2) = ".ctor";
            inst fn _ctor_f32_2(angle: f32) = ".ctor";
            inst fn get_angle() -> f32;
            inst fn get_cos() -> f32;
            static fn get_identity() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate;
            inst fn get_isValid() -> bool;
            inst fn get_sin() -> f32;
        }
    }
}
