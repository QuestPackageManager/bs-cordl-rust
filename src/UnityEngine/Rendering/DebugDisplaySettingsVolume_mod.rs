use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsVolume")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsVolume", feature = "UnityEngine+Rendering+DebugDisplaySettingsVolume")]
    class DebugDisplaySettingsVolume: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDebugDisplaySettingsData,
            crate::UnityEngine::Rendering::IDebugDisplaySettingsQuery,
        }
        fields {
            pub _volumeDebugSettings_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::IVolumeDebugSettings>,
            pub volumeComponentEnumIndex: i32,
            pub debugState: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::Rendering::VolumeComponent>>>,
        }
        consts {
            k_PanelTitle: &'static str = "Volume";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplaySettingsVolume+SettingsPanel")]
            pub SettingsPanel = crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_SettingsPanel;
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplaySettingsVolume+Strings")]
            pub Strings = crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_Strings;
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplaySettingsVolume+Styles")]
            pub Styles = crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_Styles;
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplaySettingsVolume+WidgetFactory")]
            pub WidgetFactory = crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_WidgetFactory;
        }
        methods {
            inst fn CreatePanel() -> __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable>;
            ctor fn New(volumeDebugSettings: __il::Gc<crate::UnityEngine::Rendering::IVolumeDebugSettings>);
            inst fn _ctor(volumeDebugSettings: __il::Gc<crate::UnityEngine::Rendering::IVolumeDebugSettings>) = ".ctor";
            inst fn get_AreAnySettingsActive() -> bool;
            inst fn get_volumeDebugSettings() -> __il::Gc<crate::UnityEngine::Rendering::IVolumeDebugSettings>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsVolume+SettingsPanel")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsVolume/SettingsPanel", feature = "UnityEngine+Rendering+DebugDisplaySettingsVolume+SettingsPanel")]
    class DebugDisplaySettingsVolume_SettingsPanel: crate::UnityEngine::Rendering::DebugDisplaySettingsPanel_1<__il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>> {
        fields {
            pub m_VolumeTable: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table>,
        }
        methods {
            ctor fn New(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>);
            inst fn Refresh();
            inst fn __ctor_b__0_0(_cordl__: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Field_1<__il::Gc<crate::UnityEngine::Object>>>, __: __il::Gc<crate::UnityEngine::Object>) = "<.ctor>b__0_0";
            inst fn __ctor_b__0_1(_cordl__: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Field_1<i32>>, __: i32) = "<.ctor>b__0_1";
            inst fn _ctor(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsVolume+Strings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsVolume/Strings", feature = "UnityEngine+Rendering+DebugDisplaySettingsVolume+Strings")]
    class DebugDisplaySettingsVolume_Strings: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsVolume+Styles")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsVolume/Styles", feature = "UnityEngine+Rendering+DebugDisplaySettingsVolume+Styles")]
    class DebugDisplaySettingsVolume_Styles: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsVolume+WidgetFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsVolume/WidgetFactory", feature = "UnityEngine+Rendering+DebugDisplaySettingsVolume+WidgetFactory")]
    class DebugDisplaySettingsVolume_WidgetFactory: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplaySettingsVolume+WidgetFactory+VolumeParameterChain")]
            pub VolumeParameterChain = crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_WidgetFactory_VolumeParameterChain;
        }
        methods {
            static fn CreateCameraSelector(panel: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_SettingsPanel>, refresh: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Field_1<__il::Gc<crate::UnityEngine::Object>>>, __il::Gc<crate::UnityEngine::Object>>>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_ObjectPopupField>;
            static fn CreateComponentSelector(panel: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_SettingsPanel>, refresh: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Field_1<i32>>, i32>>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_EnumField>;
            static fn CreateVolumeParameterWidget(name: __il::Gc<__il::Il2CppString>, isResultParameter: bool, param: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>, isHiddenCallback: __il::Gc<crate::System::Func_1<bool>>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateVolumeTable(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table>;
            static fn GenerateTableColumns(table: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table>, data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>, resolutionChain: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_WidgetFactory_VolumeParameterChain>>);
            static fn GenerateTableRows(table: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table>, resolutionChain: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_WidgetFactory_VolumeParameterChain>>);
            static fn GetResolutionChain(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_WidgetFactory_VolumeParameterChain>>;
            static fn GetSelectedVolumeComponent(profile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>, selectedType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Rendering::VolumeComponent>;
            static fn SetTableColumnVisibility(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>, table: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsVolume+WidgetFactory+VolumeParameterChain"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsVolume/WidgetFactory/VolumeParameterChain", feature = "UnityEngine+Rendering+DebugDisplaySettingsVolume+WidgetFactory+VolumeParameterChain")]
    struct DebugDisplaySettingsVolume_WidgetFactory_VolumeParameterChain {
        fields {
            pub nameAndTooltip: crate::UnityEngine::Rendering::DebugUI_Widget_NameAndTooltip,
            pub volumeProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>,
            pub volumeComponent: __il::Gc<crate::UnityEngine::Rendering::VolumeComponent>,
            pub volume: __il::Gc<crate::UnityEngine::Rendering::Volume>,
        }
    }
}
