use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalEntityChunk")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalEntityChunk", feature = "UnityEngine+Rendering+Universal+DecalEntityChunk")]
    class DecalEntityChunk: crate::UnityEngine::Rendering::Universal::DecalChunk {
        fields {
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub decalEntities: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::DecalEntity>,
            pub decalProjectors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector>>>,
            pub transformAccessArray: crate::UnityEngine::Jobs::TransformAccessArray,
        }
        methods {
            virtual(8) fn Dispose();
            ctor fn New();
            virtual(5) fn Push();
            virtual(6) fn RemoveAtSwapBack(entityIndex: i32);
            virtual(7) fn SetCapacity(newCapacity: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
