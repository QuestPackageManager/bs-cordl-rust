use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeStreamableAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeStreamableAsset", feature = "UnityEngine+Rendering+ProbeVolumeStreamableAsset")]
    class ProbeVolumeStreamableAsset: __il::Il2CppObject {
        fields {
            pub m_AssetGUID: __il::Gc<__il::Il2CppString>,
            pub m_StreamableAssetPath: __il::Gc<__il::Il2CppString>,
            pub m_ElementSize: i32,
            pub m_StreamableCellDescs: __il::Gc<crate::UnityEngine::Rendering::SerializedDictionary_2<i32, crate::UnityEngine::Rendering::ProbeVolumeStreamableAsset_StreamableCellDesc>>,
            pub m_Asset: __il::Gc<crate::UnityEngine::TextAsset>,
            pub m_FinalAssetPath: __il::Gc<__il::Il2CppString>,
            pub m_AssetFileHandle: crate::Unity::IO::LowLevel::Unsafe::FileHandle,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeVolumeStreamableAsset+StreamableCellDesc")]
            pub StreamableCellDesc = crate::UnityEngine::Rendering::ProbeVolumeStreamableAsset_StreamableCellDesc;
        }
        methods {
            inst fn CloseFile();
            inst fn Dispose();
            inst fn FileExists() -> bool;
            inst fn GetAssetPath() -> __il::Gc<__il::Il2CppString>;
            inst fn GetFileSize() -> i64;
            inst fn HasValidAssetReference() -> bool;
            inst fn IsOpen() -> bool;
            inst fn IsValid() -> bool;
            ctor fn New(apvStreamingAssetsPath: __il::Gc<__il::Il2CppString>, cellDescs: __il::Gc<crate::UnityEngine::Rendering::SerializedDictionary_2<i32, crate::UnityEngine::Rendering::ProbeVolumeStreamableAsset_StreamableCellDesc>>, elementSize: i32, bakingSetGUID: __il::Gc<__il::Il2CppString>, assetGUID: __il::Gc<__il::Il2CppString>);
            inst fn OpenFile() -> crate::Unity::IO::LowLevel::Unsafe::FileHandle;
            inst fn RefreshAssetPath();
            inst fn _ctor(apvStreamingAssetsPath: __il::Gc<__il::Il2CppString>, cellDescs: __il::Gc<crate::UnityEngine::Rendering::SerializedDictionary_2<i32, crate::UnityEngine::Rendering::ProbeVolumeStreamableAsset_StreamableCellDesc>>, elementSize: i32, bakingSetGUID: __il::Gc<__il::Il2CppString>, assetGUID: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_asset() -> __il::Gc<crate::UnityEngine::TextAsset>;
            inst fn get_assetGUID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_elementSize() -> i32;
            inst fn get_streamableCellDescs() -> __il::Gc<crate::UnityEngine::Rendering::SerializedDictionary_2<i32, crate::UnityEngine::Rendering::ProbeVolumeStreamableAsset_StreamableCellDesc>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeStreamableAsset+StreamableCellDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeStreamableAsset/StreamableCellDesc", feature = "UnityEngine+Rendering+ProbeVolumeStreamableAsset+StreamableCellDesc")]
    struct ProbeVolumeStreamableAsset_StreamableCellDesc {
        fields {
            pub offset: i32,
            pub elementCount: i32,
        }
    }
}
