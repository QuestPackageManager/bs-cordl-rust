use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VolumeManager")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VolumeManager", feature = "UnityEngine+Rendering+VolumeManager")]
    class VolumeManager: __il::Il2CppObject {
        fields {
            pub _stack_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>,
            pub m_BaseComponentTypeArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub _globalDefaultProfile_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>,
            pub _qualityDefaultProfile_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>,
            pub _customDefaultProfiles_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::VolumeProfile>>>,
            pub m_VolumeCollection: __il::Gc<crate::UnityEngine::Rendering::VolumeCollection>,
            pub m_ComponentsDefaultState: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::VolumeComponent>>>,
            pub m_ParametersDefaultState: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>,
            pub m_DefaultStack: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>,
            pub m_CreatedVolumeStacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::VolumeStack>>>,
            pub _isInitialized_k__BackingField: bool,
        }
        methods {
            inst fn BuildVolumeComponentDisplayList(types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Type>>>>;
            inst fn CheckDefaultVolumeState();
            inst fn CheckStack(stack: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>);
            inst fn CheckUpdateRequired(stack: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>) -> bool;
            inst fn CreateStack() -> __il::Gc<crate::UnityEngine::Rendering::VolumeStack>;
            inst fn CreateStackInternal() -> __il::Gc<crate::UnityEngine::Rendering::VolumeStack>;
            inst fn Deinitialize();
            inst fn DestroyStack(stack: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>);
            inst fn EvaluateVolumeDefaultState();
            inst fn GetVolumeComponentDefaultState(volumeComponentType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Rendering::VolumeComponent>;
            inst fn GetVolumeComponentsForDisplay(currentPipelineAssetType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Type>>>>;
            inst fn GetVolumes(layerMask: crate::UnityEngine::LayerMask) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::Volume>>>;
            inst fn GrabVolumes(mask: crate::UnityEngine::LayerMask) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Volume>>>;
            inst fn Initialize(globalDefaultVolumeProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>, qualityDefaultVolumeProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
            inst fn InitializeBaseTypesArray(globalDefaultVolumeProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
            inst fn InitializeInternal(globalDefaultVolumeProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>, qualityDefaultVolumeProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
            inst fn InitializeVolumeComponents();
            inst fn IsComponentActiveInMask<T>(layerMask: crate::UnityEngine::LayerMask) -> bool;
            static fn IsVolumeRenderedByCamera(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>, camera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            inst fn LoadBaseTypes(pipelineAssetType: __il::Gc<crate::System::Type>, globalDefaultVolumeProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
            inst fn LoadBaseTypesByDefaultVolume(rpType: __il::Gc<crate::System::Type>, globalDefaultVolumeProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
            ctor fn New();
            inst fn OnVolumeComponentChanged(component: __il::Gc<crate::UnityEngine::Rendering::VolumeComponent>);
            inst fn OnVolumeProfileChanged(profile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
            inst fn OverrideData(stack: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>, volume: __il::Gc<crate::UnityEngine::Rendering::Volume>, interpFactor: f32);
            inst fn Register_Volume1(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>) = "Register";
            inst fn Register_i32_0(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>, layer: i32) = "Register";
            inst fn ReplaceData(stack: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>);
            inst fn ResetMainStack();
            inst fn SetCustomDefaultProfiles(profiles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::VolumeProfile>>>);
            inst fn SetGlobalDefaultProfile(profile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
            inst fn SetLayerDirty(layer: i32);
            inst fn SetQualityDefaultProfile(profile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
            inst fn Unregister_Volume1(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>) = "Unregister";
            inst fn Unregister_i32_0(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>, layer: i32) = "Unregister";
            inst fn UpdateVolumeLayer(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>, prevLayer: i32, newLayer: i32);
            inst fn Update_Transform_LayerMask0(trigger: __il::Gc<crate::UnityEngine::Transform>, layerMask: crate::UnityEngine::LayerMask) = "Update";
            inst fn Update_VolumeStack_Transform_LayerMask1(stack: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>, trigger: __il::Gc<crate::UnityEngine::Transform>, layerMask: crate::UnityEngine::LayerMask) = "Update";
            static fn _EvaluateVolumeDefaultState_g__ApplyDefaultProfile_62_0(profile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>, arg1: __il::ByRefMut<__il::ValueTypePadding<8>>) = "<EvaluateVolumeDefaultState>g__ApplyDefaultProfile|62_0";
            inst fn _ctor() = ".ctor";
            inst fn get_baseComponentTypeArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn get_baseComponentTypes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
            inst fn get_customDefaultProfiles() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::VolumeProfile>>>;
            inst fn get_globalDefaultProfile() -> __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>;
            static fn get_instance() -> __il::Gc<crate::UnityEngine::Rendering::VolumeManager>;
            inst fn get_isInitialized() -> bool;
            inst fn get_qualityDefaultProfile() -> __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>;
            inst fn get_stack() -> __il::Gc<crate::UnityEngine::Rendering::VolumeStack>;
            inst fn set_baseComponentTypeArray(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            inst fn set_customDefaultProfiles(value: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::VolumeProfile>>>);
            inst fn set_globalDefaultProfile(value: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
            inst fn set_isInitialized(value: bool);
            inst fn set_qualityDefaultProfile(value: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
            inst fn set_stack(value: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>);
        }
    }
}
