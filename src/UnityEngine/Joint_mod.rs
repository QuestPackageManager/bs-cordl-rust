use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Joint")]
cordl_type! {
    #[il2cpp("UnityEngine", "Joint", feature = "UnityEngine+Joint")]
    class Joint: crate::UnityEngine::Component, marker = UnityObject {
        methods {
            inst fn GetCurrentForces(linearForce: __il::ByRefMut<crate::UnityEngine::Vector3>, angularForce: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn GetCurrentForces_Injected(_unity_self: crate::System::IntPtr, linearForce: __il::ByRefMut<crate::UnityEngine::Vector3>, angularForce: __il::ByRefMut<crate::UnityEngine::Vector3>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_anchor() -> crate::UnityEngine::Vector3;
            static fn get_anchor_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_autoConfigureConnectedAnchor() -> bool;
            static fn get_autoConfigureConnectedAnchor_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_axis() -> crate::UnityEngine::Vector3;
            static fn get_axis_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_breakForce() -> f32;
            static fn get_breakForce_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_breakTorque() -> f32;
            static fn get_breakTorque_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_connectedAnchor() -> crate::UnityEngine::Vector3;
            static fn get_connectedAnchor_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_connectedArticulationBody() -> __il::Gc<crate::UnityEngine::ArticulationBody>;
            static fn get_connectedArticulationBody_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_connectedBody() -> __il::Gc<crate::UnityEngine::Rigidbody>;
            static fn get_connectedBody_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_connectedMassScale() -> f32;
            static fn get_connectedMassScale_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_currentForce() -> crate::UnityEngine::Vector3;
            inst fn get_currentTorque() -> crate::UnityEngine::Vector3;
            inst fn get_enableCollision() -> bool;
            static fn get_enableCollision_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_enablePreprocessing() -> bool;
            static fn get_enablePreprocessing_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_massScale() -> f32;
            static fn get_massScale_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn set_anchor(value: crate::UnityEngine::Vector3);
            static fn set_anchor_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_autoConfigureConnectedAnchor(value: bool);
            static fn set_autoConfigureConnectedAnchor_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_axis(value: crate::UnityEngine::Vector3);
            static fn set_axis_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_breakForce(value: f32);
            static fn set_breakForce_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_breakTorque(value: f32);
            static fn set_breakTorque_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_connectedAnchor(value: crate::UnityEngine::Vector3);
            static fn set_connectedAnchor_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_connectedArticulationBody(value: __il::Gc<crate::UnityEngine::ArticulationBody>);
            static fn set_connectedArticulationBody_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_connectedBody(value: __il::Gc<crate::UnityEngine::Rigidbody>);
            static fn set_connectedBody_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_connectedMassScale(value: f32);
            static fn set_connectedMassScale_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_enableCollision(value: bool);
            static fn set_enableCollision_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_enablePreprocessing(value: bool);
            static fn set_enablePreprocessing_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_massScale(value: f32);
            static fn set_massScale_Injected(_unity_self: crate::System::IntPtr, value: f32);
        }
    }
}
