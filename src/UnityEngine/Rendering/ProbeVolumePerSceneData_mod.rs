use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumePerSceneData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumePerSceneData", feature = "UnityEngine+Rendering+ProbeVolumePerSceneData")]
    class ProbeVolumePerSceneData: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub serializedBakingSet: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>,
            pub sceneGUID: __il::Gc<__il::Il2CppString>,
            pub obsoleteAsset: __il::Gc<crate::UnityEngine::Rendering::ObsoleteProbeVolumeAsset>,
            pub obsoleteCellSharedDataAsset: __il::Gc<crate::UnityEngine::TextAsset>,
            pub obsoleteCellSupportDataAsset: __il::Gc<crate::UnityEngine::TextAsset>,
            pub obsoleteSerializedScenarios: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeVolumePerSceneData_ObsoleteSerializablePerScenarioDataItem>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeVolumePerSceneData+ObsoletePerScenarioData")]
            pub ObsoletePerScenarioData = crate::UnityEngine::Rendering::ProbeVolumePerSceneData_ObsoletePerScenarioData;
            #[cfg(feature = "UnityEngine+Rendering+ProbeVolumePerSceneData+ObsoleteSerializablePerScenarioDataItem")]
            pub ObsoleteSerializablePerScenarioDataItem = crate::UnityEngine::Rendering::ProbeVolumePerSceneData_ObsoleteSerializablePerScenarioDataItem;
        }
        methods {
            inst fn Clear();
            inst fn Initialize();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn QueueSceneLoading();
            inst fn QueueSceneRemoval();
            inst fn ResolveCellData() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_bakingSet() -> __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ProbeVolumePerSceneData+ObsoletePerScenarioData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumePerSceneData/ObsoletePerScenarioData", feature = "UnityEngine+Rendering+ProbeVolumePerSceneData+ObsoletePerScenarioData")]
    struct ProbeVolumePerSceneData_ObsoletePerScenarioData {
        fields {
            pub sceneHash: i32,
            pub cellDataAsset: __il::Gc<crate::UnityEngine::TextAsset>,
            pub cellOptionalDataAsset: __il::Gc<crate::UnityEngine::TextAsset>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ProbeVolumePerSceneData+ObsoleteSerializablePerScenarioDataItem"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumePerSceneData/ObsoleteSerializablePerScenarioDataItem", feature = "UnityEngine+Rendering+ProbeVolumePerSceneData+ObsoleteSerializablePerScenarioDataItem")]
    struct ProbeVolumePerSceneData_ObsoleteSerializablePerScenarioDataItem {
        fields {
            pub scenario: __il::Gc<__il::Il2CppString>,
            pub data: crate::UnityEngine::Rendering::ProbeVolumePerSceneData_ObsoletePerScenarioData,
        }
    }
}
