use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsPanel")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsPanel", feature = "UnityEngine+Rendering+DebugDisplaySettingsPanel")]
    class DebugDisplaySettingsPanel: __il::Il2CppObject, contract = DebugDisplaySettingsPanel_Methods {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::Rendering::IDebugDisplaySettingsPanel,
            crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable,
        }
        fields {
            pub m_Widgets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>,
            pub m_DisplayInfo: __il::Gc<crate::UnityEngine::Rendering::DisplayInfoAttribute>,
        }
        methods {
            inst fn AddWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            inst fn Clear();
            virtual(11) fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(10) fn get_Flags() -> crate::UnityEngine::Rendering::DebugUI_Flags;
            virtual(9) fn get_Order() -> i32;
            virtual(8) fn get_PanelName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Widgets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>;
        }
    }
}
