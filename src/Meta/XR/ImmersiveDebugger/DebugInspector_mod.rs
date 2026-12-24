use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+DebugInspector")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "DebugInspector", feature = "Meta+XR+ImmersiveDebugger+DebugInspector")]
    class DebugInspector: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _category: __il::Gc<__il::Il2CppString>,
            pub registry: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspector_InspectionRegistry>,
        }
        types {
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+DebugInspector+InspectionRegistry")]
            pub InspectionRegistry = crate::Meta::XR::ImmersiveDebugger::DebugInspector_InspectionRegistry;
        }
        methods {
            inst fn Initialize();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
            inst fn get_Category() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Registry() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspector_InspectionRegistry>;
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+DebugInspector+InspectionRegistry")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "DebugInspector/InspectionRegistry", feature = "Meta+XR+ImmersiveDebugger+DebugInspector+InspectionRegistry")]
    class DebugInspector_InspectionRegistry: __il::Il2CppObject {
        fields {
            pub handles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::InspectedHandle>>>,
        }
        methods {
            inst fn Initialize(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspector>);
            ctor fn New();
            inst fn TryGetHandle(component: __il::Gc<crate::UnityEngine::Component>, inspectedHandle: __il::ByRefMut<__il::Gc<crate::Meta::XR::ImmersiveDebugger::InspectedHandle>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Handles() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::InspectedHandle>>>;
        }
    }
}
