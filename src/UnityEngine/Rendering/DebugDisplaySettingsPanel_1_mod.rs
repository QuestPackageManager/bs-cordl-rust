use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsPanel_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsPanel`1", feature = "UnityEngine+Rendering+DebugDisplaySettingsPanel_1")]
    class DebugDisplaySettingsPanel_1<T>: crate::UnityEngine::Rendering::DebugDisplaySettingsPanel, contract = DebugDisplaySettingsPanel_1_Methods {
        fields {
            pub m_Data: T,
        }
        methods {
            ctor fn New(data: T);
            inst fn _ctor(data: T) = ".ctor";
            inst fn get_data() -> T;
            inst fn set_data(value: T);
        }
    }
}
