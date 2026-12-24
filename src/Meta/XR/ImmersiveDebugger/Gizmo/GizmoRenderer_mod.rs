use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Gizmo+GizmoRenderer")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Gizmo", "GizmoRenderer", feature = "Meta+XR+ImmersiveDebugger+Gizmo+GizmoRenderer")]
    class GizmoRenderer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _gizmoType: crate::Meta::XR::ImmersiveDebugger::DebugGizmoType,
            pub _gizmoColor: crate::UnityEngine::Color,
            pub _dataSource: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New();
            inst fn SetUpGizmo(gizmoType: crate::Meta::XR::ImmersiveDebugger::DebugGizmoType, gizmoColor: crate::UnityEngine::Color);
            inst fn Start();
            inst fn Update();
            inst fn UpdateDataSource(dataSource: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
