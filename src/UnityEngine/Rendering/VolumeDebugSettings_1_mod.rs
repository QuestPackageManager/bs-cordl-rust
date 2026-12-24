use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VolumeDebugSettings_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VolumeDebugSettings`1", feature = "UnityEngine+Rendering+VolumeDebugSettings_1")]
    class VolumeDebugSettings_1<T>: __il::Il2CppObject, contract = VolumeDebugSettings_1_Methods {
        implements {
            crate::UnityEngine::Rendering::IVolumeDebugSettings,
        }
        fields {
            pub _selectedComponent_k__BackingField: i32,
            pub m_SelectedCameraIndex: i32,
            pub m_CamerasArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>,
            pub m_Cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>,
            pub _targetRenderPipeline_k__BackingField: __il::Gc<crate::System::Type>,
            pub weights: __il::Gc<__il::Il2CppArray<f32>>,
            pub volumes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::Volume>>>,
            pub savedStates: __il::Gc<__il::RankedArray<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>, 2>>,
        }
        methods {
            inst fn ChangedStates(newStates: __il::Gc<__il::RankedArray<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>, 2>>) -> bool;
            static fn ComponentDisplayName(component: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            inst fn ComputeWeight(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>, triggerPos: crate::UnityEngine::Vector3) -> f32;
            inst fn GetParameter_FieldInfo1(field: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<crate::UnityEngine::Rendering::VolumeParameter> = "GetParameter";
            inst fn GetParameter_VolumeComponent_FieldInfo0(component: __il::Gc<crate::UnityEngine::Rendering::VolumeComponent>, field: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<crate::UnityEngine::Rendering::VolumeParameter> = "GetParameter";
            inst fn GetParameter_Volume_FieldInfo2(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>, field: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<crate::UnityEngine::Rendering::VolumeParameter> = "GetParameter";
            inst fn GetStates() -> __il::Gc<__il::RankedArray<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>, 2>>;
            inst fn GetVolumeWeight(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>) -> f32;
            inst fn GetVolumes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::Volume>>>;
            ctor fn New();
            inst fn RefreshVolumes(newVolumes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::Volume>>>) -> bool;
            static fn RegisterCamera(additionalCamera: T);
            static fn UnRegisterCamera(additionalCamera: T);
            inst fn VolumeHasInfluence(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>) -> bool;
            inst fn _ctor() = ".ctor";
            static fn get_additionalCameraDatas() -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            inst fn get_cameras() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Camera>>>;
            static fn get_componentTypes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>;
            inst fn get_selectedCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_selectedCameraIndex() -> i32;
            abstract(20) fn get_selectedCameraLayerMask() -> crate::UnityEngine::LayerMask;
            abstract(21) fn get_selectedCameraPosition() -> crate::UnityEngine::Vector3;
            abstract(19) fn get_selectedCameraVolumeStack() -> __il::Gc<crate::UnityEngine::Rendering::VolumeStack>;
            inst fn get_selectedComponent() -> i32;
            inst fn get_selectedComponentType() -> __il::Gc<crate::System::Type>;
            virtual(22) fn get_targetRenderPipeline() -> __il::Gc<crate::System::Type>;
            inst fn get_volumeComponentsPathAndType() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Type>>>>;
            static fn set_additionalCameraDatas(value: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            inst fn set_selectedCameraIndex(value: i32);
            inst fn set_selectedComponent(value: i32);
            inst fn set_selectedComponentType(value: __il::Gc<crate::System::Type>);
        }
    }
}
