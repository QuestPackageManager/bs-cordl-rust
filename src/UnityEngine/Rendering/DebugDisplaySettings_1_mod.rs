use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettings_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettings`1", feature = "UnityEngine+Rendering+DebugDisplaySettings_1")]
    class DebugDisplaySettings_1<T>: __il::Il2CppObject, contract = DebugDisplaySettings_1_Methods {
        implements {
            crate::UnityEngine::Rendering::IDebugDisplaySettings,
        }
        fields {
            pub m_Settings: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsData>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplaySettings_1+IDebugDisplaySettingsDataComparer")]
            pub IDebugDisplaySettingsDataComparer = crate::UnityEngine::Rendering::DebugDisplaySettings_1_IDebugDisplaySettingsDataComparer<T>;
        }
        methods {
            inst fn Add<TData>(newData: TData) -> TData;
            inst fn ForEach(onExecute: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsData>>>);
            ctor fn New();
            virtual(10) fn Reset();
            virtual(11) fn TryGetScreenClearColor(color: __il::ByRefMut<crate::UnityEngine::Color>) -> bool;
            inst fn UnityEngine_Rendering_IDebugDisplaySettings_Add(newData: __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsData>) -> __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsData> = "UnityEngine.Rendering.IDebugDisplaySettings.Add";
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_AreAnySettingsActive() -> bool;
            static fn get_Instance() -> T;
            virtual(9) fn get_IsLightingActive() -> bool;
            virtual(8) fn get_IsPostProcessingAllowed() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettings_1+IDebugDisplaySettingsDataComparer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettings`1/IDebugDisplaySettingsDataComparer", feature = "UnityEngine+Rendering+DebugDisplaySettings_1+IDebugDisplaySettingsDataComparer")]
    class DebugDisplaySettings_1_IDebugDisplaySettingsDataComparer<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsData>>,
        }
        methods {
            inst fn Equals(x: __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsData>, y: __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsData>) -> bool;
            inst fn GetHashCode(obj: __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsData>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
