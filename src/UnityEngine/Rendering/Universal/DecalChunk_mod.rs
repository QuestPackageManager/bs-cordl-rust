use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalChunk")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalChunk", feature = "UnityEngine+Rendering+Universal+DecalChunk")]
    class DecalChunk: __il::Il2CppObject, contract = DecalChunk_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _count_k__BackingField: i32,
            pub _capacity_k__BackingField: i32,
            pub _currentJobHandle_k__BackingField: crate::Unity::Jobs::JobHandle,
        }
        methods {
            virtual(8) fn Dispose();
            ctor fn New();
            virtual(5) fn Push();
            inst fn RemoveAtSwapBack_ByRefMut_i32_i32_1<T>(array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>, index: i32, count: i32) = "RemoveAtSwapBack";
            inst fn RemoveAtSwapBack_ByRefMut_i32_i32_2<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, index: i32, count: i32) = "RemoveAtSwapBack";
            abstract(6) fn RemoveAtSwapBack_i32_0(index: i32) = "RemoveAtSwapBack";
            inst fn ResizeNativeArray(array: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccessArray>, decalProjectors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector>>>, capacity: i32);
            abstract(7) fn SetCapacity(capacity: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_capacity() -> i32;
            inst fn get_count() -> i32;
            inst fn get_currentJobHandle() -> crate::Unity::Jobs::JobHandle;
            inst fn set_capacity(value: i32);
            inst fn set_count(value: i32);
            inst fn set_currentJobHandle(value: crate::Unity::Jobs::JobHandle);
        }
    }
}
