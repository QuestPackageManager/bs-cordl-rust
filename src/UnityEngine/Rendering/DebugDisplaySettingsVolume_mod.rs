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
            pub m_SelectedComponentIndex: i32,
            pub m_SelectedCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub m_VolumeInterpolatedResults: __il::Gc<crate::UnityEngine::Rendering::VolumeComponent>,
            pub m_StoreStackInterpolatedValues: bool,
            pub m_InfluenceVolumes: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::Volume>>>,
            pub m_VolumesWeights: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<crate::UnityEngine::Rendering::Volume>, f32>>>,
            pub volumeComponentEnumIndex: i32,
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
            static fn AreVolumesChanged(influenceVolumes: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::Volume>>>, volumesWeights: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<crate::UnityEngine::Rendering::Volume>, f32>>>) -> bool;
            inst fn ClearInterpolationData();
            inst fn CreatePanel() -> __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable>;
            inst fn DestroyVolumeInterpolatedResults();
            static fn ExtractResult(param: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetVolumeWeight(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>) -> f32;
            inst fn GetVolumesList() -> __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::Volume>>>;
            ctor fn New_1();
            ctor fn New_IVolumeDebugSettings0(volumeDebugSettings: __il::Gc<crate::UnityEngine::Rendering::IVolumeDebugSettings>);
            inst fn OnBeginVolumeStackUpdate(stack: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>, camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn OnEndVolumeStackUpdate(stack: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>, camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn OnSelectionChanged();
            inst fn OnVolumeStackInterpolated(stack: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>, volume: __il::Gc<crate::UnityEngine::Rendering::Volume>, interpolationFactor: f32);
            inst fn UnityEngine_Rendering_IDebugDisplaySettingsData_Reset() = "UnityEngine.Rendering.IDebugDisplaySettingsData.Reset";
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_IVolumeDebugSettings0(volumeDebugSettings: __il::Gc<crate::UnityEngine::Rendering::IVolumeDebugSettings>) = ".ctor";
            inst fn get_AreAnySettingsActive() -> bool;
            inst fn get_resultVolumeComponent() -> __il::Gc<crate::UnityEngine::Rendering::VolumeComponent>;
            inst fn get_selectedCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_selectedComponent() -> i32;
            inst fn get_selectedComponentType() -> __il::Gc<crate::System::Type>;
            inst fn get_volumeComponentsPathAndType() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Type>>>>;
            inst fn get_volumeDebugSettings() -> __il::Gc<crate::UnityEngine::Rendering::IVolumeDebugSettings>;
            inst fn set_selectedCamera(value: __il::Gc<crate::UnityEngine::Camera>);
            inst fn set_selectedComponent(value: i32);
            inst fn set_selectedComponentType(value: __il::Gc<crate::System::Type>);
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
            virtual(11) fn Dispose();
            ctor fn New(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>);
            inst fn OnVolumeInfluenceChanged(sender: __il::Gc<crate::UnityEngine::Rendering::ObservableList_1<__il::Gc<crate::UnityEngine::Rendering::Volume>>>, e: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventArgs_1<__il::Gc<crate::UnityEngine::Rendering::Volume>>>);
            inst fn Refresh();
            inst fn _ctor(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>) = ".ctor";
            virtual(10) fn get_Flags() -> crate::UnityEngine::Rendering::DebugUI_Flags;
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
            static fn CreateCameraSelector(panel: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_SettingsPanel>, refresh: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Field_1<__il::Gc<crate::UnityEngine::Object>>>, __il::Gc<crate::UnityEngine::Object>>>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_CameraSelector>;
            static fn CreateComponentSelector(panel: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_SettingsPanel>, refresh: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Field_1<i32>>, i32>>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_EnumField>;
            static fn CreateVolumeParameterWidget(name: __il::Gc<__il::Il2CppString>, isResultParameter: bool, param: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateVolumeTable(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table>;
            static fn GenerateTableColumns(table: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table>, data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>, resolutionChain: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_WidgetFactory_VolumeParameterChain>>);
            static fn GenerateTableRows(table: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table>, resolutionChain: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_WidgetFactory_VolumeParameterChain>>);
            static fn GetResolutionChain(data: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume_WidgetFactory_VolumeParameterChain>>;
            static fn GetSelectedVolumeComponent(profile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>, selectedType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Rendering::VolumeComponent>;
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
