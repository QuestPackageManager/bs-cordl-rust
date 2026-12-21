use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsStats_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsStats`1", feature = "UnityEngine+Rendering+DebugDisplaySettingsStats_1")]
    class DebugDisplaySettingsStats_1<TProfileId>: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDebugDisplaySettingsData,
            crate::UnityEngine::Rendering::IDebugDisplaySettingsQuery,
        }
        fields {
            pub _debugDisplayStats_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayStats_1<TProfileId>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplaySettingsStats_1+StatsPanel")]
            pub StatsPanel = crate::UnityEngine::Rendering::DebugDisplaySettingsStats_1_StatsPanel<TProfileId>;
        }
        methods {
            inst fn CreatePanel() -> __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable>;
            ctor fn New(debugDisplayStats: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayStats_1<TProfileId>>);
            inst fn _ctor(debugDisplayStats: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayStats_1<TProfileId>>) = ".ctor";
            inst fn get_AreAnySettingsActive() -> bool;
            inst fn get_debugDisplayStats() -> __il::Gc<crate::UnityEngine::Rendering::DebugDisplayStats_1<TProfileId>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsStats_1+StatsPanel")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsStats`1/StatsPanel", feature = "UnityEngine+Rendering+DebugDisplaySettingsStats_1+StatsPanel")]
    class DebugDisplaySettingsStats_1_StatsPanel<TProfileId>: crate::UnityEngine::Rendering::DebugDisplaySettingsPanel {
        fields {
            pub m_Data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsStats_1<TProfileId>>,
        }
        methods {
            virtual(11) fn Dispose();
            ctor fn New(displaySettingsStats: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsStats_1<TProfileId>>);
            inst fn _ctor(displaySettingsStats: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsStats_1<TProfileId>>) = ".ctor";
            virtual(10) fn get_Flags() -> crate::UnityEngine::Rendering::DebugUI_Flags;
        }
    }
}
