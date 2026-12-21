use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsBody")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsBody", feature = "UnityEngine+LowLevelPhysics2D+PhysicsBody")]
    struct PhysicsBody {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody>,
        }
        fields {
            pub m_Index1: i32,
            pub m_World0: u16,
            pub m_Generation: u16,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsBody+BodyConstraints")]
            pub BodyConstraints = crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyConstraints;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsBody+BodyType")]
            pub BodyType = crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyType;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsBody+TransformWriteMode")]
            pub TransformWriteMode = crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteMode;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsBody+TransformWriteTween")]
            pub TransformWriteTween = crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PhysicsBody1(other: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_callbackTarget() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_isValid() -> bool;
            inst fn get_type() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyType;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsBody+BodyConstraints")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsBody/BodyConstraints")]
    enum PhysicsBody_BodyConstraints: i32 {
        All = 7i32,
        None = 0i32,
        Position = 3i32,
        PositionX = 1i32,
        PositionY = 2i32,
        Rotation = 4i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsBody+BodyType")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsBody/BodyType")]
    enum PhysicsBody_BodyType: i32 {
        Dynamic = 0i32,
        Kinematic = 1i32,
        Static = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsBody+TransformWriteMode")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsBody/TransformWriteMode")]
    enum PhysicsBody_TransformWriteMode: i32 {
        Current = 0i32,
        Extrapolate = 2i32,
        Interpolate = 1i32,
        Off = 3i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsBody+TransformWriteTween")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsBody/TransformWriteTween", feature = "UnityEngine+LowLevelPhysics2D+PhysicsBody+TransformWriteTween")]
    struct PhysicsBody_TransformWriteTween {
        fields {
            pub m_Body: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
            pub m_TransformWriteMode: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteMode,
            pub m_PhysicsTransform: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
            pub m_LinearVelocity: crate::UnityEngine::Vector2,
            pub m_AngularVelocity: f32,
            pub m_PositionFrom: crate::UnityEngine::Vector3,
            pub m_RotationFrom: crate::UnityEngine::Quaternion,
        }
        methods {
            inst fn get_angularVelocity() -> f32;
            inst fn get_body() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsBody;
            inst fn get_linearVelocity() -> crate::UnityEngine::Vector2;
            inst fn get_physicsTransform() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform;
            inst fn get_positionFrom() -> crate::UnityEngine::Vector3;
            inst fn get_rotationFrom() -> crate::UnityEngine::Quaternion;
            inst fn get_transformWriteMode() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteMode;
            inst fn set_positionFrom(value: crate::UnityEngine::Vector3);
            inst fn set_rotationFrom(value: crate::UnityEngine::Quaternion);
        }
    }
}
