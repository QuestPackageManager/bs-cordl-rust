use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDebugDisplaySettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IDebugDisplaySettings", feature = "UnityEngine+Rendering+IDebugDisplaySettings")]
    interface IDebugDisplaySettings, contract = IDebugDisplaySettings_Methods {
        methods {
            virtual(2) fn Add(newData: __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsData>) -> __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsData>;
            virtual(1) fn ForEach(onExecute: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsData>>>);
            virtual(0) fn Reset();
        }
    }
}
