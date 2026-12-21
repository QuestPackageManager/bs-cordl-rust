use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsJoint")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsJoint", feature = "UnityEngine+LowLevelPhysics2D+PhysicsJoint")]
    struct PhysicsJoint {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint>,
        }
        fields {
            pub index1: i32,
            pub world0: u16,
            pub generation: u16,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsJoint+JointType")]
            pub JointType = crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint_JointType;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PhysicsJoint1(other: crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_callbackTarget() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_isValid() -> bool;
            inst fn get_jointType() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint_JointType;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsJoint+JointType")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsJoint/JointType")]
    enum PhysicsJoint_JointType: i32 {
        DistanceJoint = 0i32,
        FixedJoint = 5i32,
        HingeJoint = 4i32,
        IgnoreJoint = 1i32,
        RelativeJoint = 2i32,
        SliderJoint = 3i32,
        WheelJoint = 6i32,
    }
}
