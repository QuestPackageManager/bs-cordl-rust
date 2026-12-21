use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VolumeCollection")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VolumeCollection", feature = "UnityEngine+Rendering+VolumeCollection")]
    class VolumeCollection: __il::Il2CppObject {
        fields {
            pub m_SortedVolumes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Volume>>>>>,
            pub m_Volumes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Volume>>>,
            pub m_SortNeeded: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, bool>>,
        }
        consts {
            k_MaxLayerCount: i32 = 32i32;
        }
        methods {
            inst fn ChangeLayer(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>, previousLayerIndex: i32, currentLayerIndex: i32) -> bool;
            inst fn GrabVolumes(mask: crate::UnityEngine::LayerMask) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Volume>>>;
            inst fn IsComponentActiveInMask<T>(layerMask: crate::UnityEngine::LayerMask) -> bool;
            ctor fn New();
            inst fn Register(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>, layer: i32) -> bool;
            inst fn SetLayerIndexDirty(layerIndex: i32);
            static fn SortByPriority(volumes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Volume>>>);
            inst fn Unregister(volume: __il::Gc<crate::UnityEngine::Rendering::Volume>, layer: i32) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_count() -> i32;
        }
    }
}
