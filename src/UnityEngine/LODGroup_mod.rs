use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LODGroup")]
cordl_type! {
    #[il2cpp("UnityEngine", "LODGroup", feature = "UnityEngine+LODGroup")]
    class LODGroup: crate::UnityEngine::Component, marker = UnityObject {
        methods {
            inst fn GetLODs() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::LOD>>;
            static fn GetLODs_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::LOD>>;
            inst fn get_localReferencePoint() -> crate::UnityEngine::Vector3;
            static fn get_localReferencePoint_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_size() -> f32;
            static fn get_size_Injected(_unity_self: crate::System::IntPtr) -> f32;
        }
    }
}
