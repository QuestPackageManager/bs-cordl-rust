use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Gizmo+GizmoTypesRegistry")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Gizmo", "GizmoTypesRegistry", feature = "Meta+XR+ImmersiveDebugger+Gizmo+GizmoTypesRegistry")]
    class GizmoTypesRegistry: __il::Il2CppObject {
        methods {
            static fn Init();
            static fn InitGizmos();
            static fn IsValidDataTypeForGizmoType(_cordl_type: __il::Gc<crate::System::Type>, gizmoType: crate::Meta::XR::ImmersiveDebugger::DebugGizmoType) -> bool;
            static fn RegisterGizmoType(gizmoType: crate::Meta::XR::ImmersiveDebugger::DebugGizmoType, dataSourceType: __il::Gc<crate::System::Type>, renderDelegate: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>);
            static fn RenderGizmo(_cordl_type: crate::Meta::XR::ImmersiveDebugger::DebugGizmoType, dataSource: __il::Gc<__il::Il2CppObject>);
        }
    }
}
