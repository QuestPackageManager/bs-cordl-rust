use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalEntityManager")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalEntityManager", feature = "UnityEngine+Rendering+Universal+DecalEntityManager")]
    class DecalEntityManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub entityChunks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityChunk>>>,
            pub cachedChunks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>>>,
            pub culledChunks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::DecalCulledChunk>>>,
            pub drawCallChunks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawCallChunk>>>,
            pub chunkCount: i32,
            pub m_AddDecalSampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_ResizeChunks: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_SortChunks: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_DecalEntityIndexer: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityIndexer>,
            pub m_MaterialToChunkIndex: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Material>, i32>>,
            pub m_CombinedChunks: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::Universal::DecalEntityManager_CombinedChunks>>,
            pub m_CombinedChunkRemmap: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_ErrorMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_DecalProjectorMesh: __il::Gc<crate::UnityEngine::Mesh>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DecalEntityManager+CombinedChunks")]
            pub CombinedChunks = crate::UnityEngine::Rendering::Universal::DecalEntityManager_CombinedChunks;
        }
        methods {
            inst fn CreateChunkIndex(material: __il::Gc<crate::UnityEngine::Material>) -> i32;
            inst fn CreateDecalEntity(decalProjector: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector>) -> crate::UnityEngine::Rendering::Universal::DecalEntity;
            inst fn DestroyDecalEntity(decalEntity: crate::UnityEngine::Rendering::Universal::DecalEntity);
            inst fn Dispose();
            inst fn IsValid(decalEntity: crate::UnityEngine::Rendering::Universal::DecalEntity) -> bool;
            ctor fn New();
            inst fn Update();
            inst fn UpdateAllDecalEntitiesData();
            inst fn UpdateDecalEntityData(decalEntity: crate::UnityEngine::Rendering::Universal::DecalEntity, decalProjector: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector>);
            inst fn _ctor() = ".ctor";
            inst fn get_decalProjectorMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn get_errorMaterial() -> __il::Gc<crate::UnityEngine::Material>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalEntityManager+CombinedChunks")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalEntityManager/CombinedChunks", feature = "UnityEngine+Rendering+Universal+DecalEntityManager+CombinedChunks")]
    struct DecalEntityManager_CombinedChunks {
        fields {
            pub entityChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityChunk>,
            pub cachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>,
            pub culledChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCulledChunk>,
            pub drawCallChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawCallChunk>,
            pub previousChunkIndex: i32,
            pub valid: bool,
        }
    }
}
