use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VariableMovementDataProviderDebugWindow")]
cordl_type! {
    #[il2cpp("", "VariableMovementDataProviderDebugWindow", feature = "VariableMovementDataProviderDebugWindow")]
    class VariableMovementDataProviderDebugWindow: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>,
            pub _njs: f32,
        }
        methods {
            ctor fn New();
            inst fn OnGUI();
            inst fn _ctor() = ".ctor";
        }
    }
}
