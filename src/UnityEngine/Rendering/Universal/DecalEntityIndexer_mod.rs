use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalEntityIndexer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalEntityIndexer", feature = "UnityEngine+Rendering+Universal+DecalEntityIndexer")]
    class DecalEntityIndexer: __il::Il2CppObject {
        fields {
            pub m_Entities: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::Universal::DecalEntityIndexer_DecalEntityItem>>,
            pub m_FreeIndices: __il::Gc<crate::System::Collections::Generic::Queue_1<i32>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DecalEntityIndexer+DecalEntityItem")]
            pub DecalEntityItem = crate::UnityEngine::Rendering::Universal::DecalEntityIndexer_DecalEntityItem;
        }
        methods {
            inst fn Clear();
            inst fn CreateDecalEntity(arrayIndex: i32, chunkIndex: i32) -> crate::UnityEngine::Rendering::Universal::DecalEntity;
            inst fn DestroyDecalEntity(decalEntity: crate::UnityEngine::Rendering::Universal::DecalEntity);
            inst fn GetItem(decalEntity: crate::UnityEngine::Rendering::Universal::DecalEntity) -> crate::UnityEngine::Rendering::Universal::DecalEntityIndexer_DecalEntityItem;
            inst fn IsValid(decalEntity: crate::UnityEngine::Rendering::Universal::DecalEntity) -> bool;
            ctor fn New();
            inst fn RemapChunkIndices(remaper: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn UpdateIndex(decalEntity: crate::UnityEngine::Rendering::Universal::DecalEntity, newArrayIndex: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalEntityIndexer+DecalEntityItem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalEntityIndexer/DecalEntityItem", feature = "UnityEngine+Rendering+Universal+DecalEntityIndexer+DecalEntityItem")]
    struct DecalEntityIndexer_DecalEntityItem {
        fields {
            pub chunkIndex: i32,
            pub arrayIndex: i32,
            pub version: i32,
        }
    }
}
