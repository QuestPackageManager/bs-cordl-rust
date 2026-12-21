use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplayGPUResidentDrawer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplayGPUResidentDrawer", feature = "UnityEngine+Rendering+DebugDisplayGPUResidentDrawer")]
    class DebugDisplayGPUResidentDrawer: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDebugDisplaySettingsData,
            crate::UnityEngine::Rendering::IDebugDisplaySettingsQuery,
        }
        fields {
            pub occluderDebugViewEnable: bool,
            pub occluderContextStats: bool,
            pub occluderDebugViewRange: crate::UnityEngine::Vector2,
            pub occluderDebugViewIndex: i32,
        }
        consts {
            k_FormatString: &'static str = "{0}";
            k_MaxContextCount: i32 = 16i32;
            k_MaxOcclusionPassCount: i32 = 32i32;
            k_MaxViewCount: i32 = 32i32;
            k_RefreshRate: f32 = 0.2f32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplayGPUResidentDrawer+SettingsPanel")]
            pub SettingsPanel = crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer_SettingsPanel;
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplayGPUResidentDrawer+Strings")]
            pub Strings = crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer_Strings;
        }
        methods {
            static fn AddInstanceCullerViewDataRow(viewIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table_Row>;
            static fn AddInstanceOcclusionPassDataRow(eventIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table_Row>;
            static fn AddOcclusionContextDataRow(index: i32) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table_Row>;
            static fn CulledInstancesString(stats: __il::ByRef<crate::UnityEngine::Rendering::InstanceOcclusionEventStats>) -> __il::Gc<__il::Il2CppObject>;
            static fn CulledPrimitivesString(stats: __il::ByRef<crate::UnityEngine::Rendering::InstanceOcclusionEventStats>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetInstanceCullerViewCount() -> i32;
            static fn GetInstanceCullerViewStats(viewIndex: i32) -> crate::UnityEngine::Rendering::InstanceCullerViewStats;
            static fn GetInstanceOcclusionEventCount() -> i32;
            static fn GetInstanceOcclusionEventStats(passIndex: i32) -> crate::UnityEngine::Rendering::InstanceOcclusionEventStats;
            static fn GetOccluderStats(occluderIndex: i32) -> crate::UnityEngine::Rendering::DebugOccluderStats;
            inst fn GetOccluderViewInstanceID(viewInstanceID: __il::ByRefMut<i32>) -> bool;
            static fn GetOcclusionContextsCounts() -> i32;
            ctor fn New();
            static fn OccluderVersionString(stats: __il::ByRef<crate::UnityEngine::Rendering::InstanceOcclusionEventStats>) -> __il::Gc<__il::Il2CppObject>;
            static fn OcclusionTestString(stats: __il::ByRef<crate::UnityEngine::Rendering::InstanceOcclusionEventStats>) -> __il::Gc<__il::Il2CppObject>;
            inst fn TryGetScreenClearColor(color: __il::ByRefMut<crate::UnityEngine::Color>) -> bool;
            inst fn UnityEngine_Rendering_IDebugDisplaySettingsData_CreatePanel() -> __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable> = "UnityEngine.Rendering.IDebugDisplaySettingsData.CreatePanel";
            static fn VisibleInstancesString(stats: __il::ByRef<crate::UnityEngine::Rendering::InstanceOcclusionEventStats>) -> __il::Gc<__il::Il2CppObject>;
            static fn VisiblePrimitivesString(stats: __il::ByRef<crate::UnityEngine::Rendering::InstanceOcclusionEventStats>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
            inst fn get_AreAnySettingsActive() -> bool;
            inst fn get_IsLightingActive() -> bool;
            inst fn get_IsPostProcessingAllowed() -> bool;
            inst fn get_displayBatcherStats() -> bool;
            inst fn get_occlusionTestOverlayCountVisible() -> bool;
            inst fn get_occlusionTestOverlayEnable() -> bool;
            inst fn get_overrideOcclusionTestToAlwaysPass() -> bool;
            inst fn set_displayBatcherStats(value: bool);
            inst fn set_occlusionTestOverlayCountVisible(value: bool);
            inst fn set_occlusionTestOverlayEnable(value: bool);
            inst fn set_overrideOcclusionTestToAlwaysPass(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplayGPUResidentDrawer+SettingsPanel")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplayGPUResidentDrawer/SettingsPanel", feature = "UnityEngine+Rendering+DebugDisplayGPUResidentDrawer+SettingsPanel")]
    class DebugDisplayGPUResidentDrawer_SettingsPanel: crate::UnityEngine::Rendering::DebugDisplaySettingsPanel {
        methods {
            inst fn AddInstanceCullingStatsWidget(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>);
            inst fn AddOcclusionContextStatsWidget(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>);
            ctor fn New(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>);
            inst fn _ctor(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>) = ".ctor";
            virtual(10) fn get_Flags() -> crate::UnityEngine::Rendering::DebugUI_Flags;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplayGPUResidentDrawer+Strings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplayGPUResidentDrawer/Strings", feature = "UnityEngine+Rendering+DebugDisplayGPUResidentDrawer+Strings")]
    class DebugDisplayGPUResidentDrawer_Strings: __il::Il2CppObject {
        consts {
            drawerSettingsContainerName: &'static str = "GPU Resident Drawer Settings";
            occlusionCullingTitle: &'static str = "Occlusion Culling";
        }
    }
}
