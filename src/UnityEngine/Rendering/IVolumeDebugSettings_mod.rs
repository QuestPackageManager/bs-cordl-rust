use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IVolumeDebugSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IVolumeDebugSettings", feature = "UnityEngine+Rendering+IVolumeDebugSettings")]
    interface IVolumeDebugSettings, contract = IVolumeDebugSettings_Methods {
        methods {
            virtual(14) fn GetVolumeWeight(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>) -> f32;
            virtual(11) fn GetVolumes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::Volume>>>;
            virtual(13) fn RefreshVolumes(newVolumes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::Volume>>>) -> bool;
            virtual(12) fn VolumeHasInfluence(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>) -> bool;
            virtual(3) fn get_cameras() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Camera>>>;
            virtual(2) fn get_selectedCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            virtual(4) fn get_selectedCameraIndex() -> i32;
            virtual(7) fn get_selectedCameraLayerMask() -> crate::UnityEngine::LayerMask;
            virtual(8) fn get_selectedCameraPosition() -> crate::UnityEngine::Vector3;
            virtual(6) fn get_selectedCameraVolumeStack() -> __il::Gc<crate::UnityEngine::Rendering::VolumeStack>;
            virtual(0) fn get_selectedComponent() -> i32;
            virtual(9) fn get_selectedComponentType() -> __il::Gc<crate::System::Type>;
            virtual(5) fn set_selectedCameraIndex(value: i32);
            virtual(1) fn set_selectedComponent(value: i32);
            virtual(10) fn set_selectedComponentType(value: __il::Gc<crate::System::Type>);
        }
    }
}
