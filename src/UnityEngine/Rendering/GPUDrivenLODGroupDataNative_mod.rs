use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenLODGroupDataNative")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenLODGroupDataNative", feature = "UnityEngine+Rendering+GPUDrivenLODGroupDataNative")]
    struct GPUDrivenLODGroupDataNative {
        fields {
            pub lodGroupID: __il::Gc<__il::Il2CppObject>,
            pub lodOffset: __il::Gc<__il::Il2CppObject>,
            pub lodCount: __il::Gc<__il::Il2CppObject>,
            pub fadeMode: __il::Gc<__il::Il2CppObject>,
            pub worldSpaceReferencePoint: __il::Gc<__il::Il2CppObject>,
            pub worldSpaceSize: __il::Gc<__il::Il2CppObject>,
            pub renderersCount: __il::Gc<__il::Il2CppObject>,
            pub lastLODIsBillboard: __il::Gc<__il::Il2CppObject>,
            pub forceLODMask: __il::Gc<__il::Il2CppObject>,
            pub lodGroupCount: i32,
            pub invalidLODGroupID: __il::Gc<__il::Il2CppObject>,
            pub invalidLODGroupCount: i32,
            pub lodRenderersCount: __il::Gc<__il::Il2CppObject>,
            pub lodScreenRelativeTransitionHeight: __il::Gc<__il::Il2CppObject>,
            pub lodFadeTransitionWidth: __il::Gc<__il::Il2CppObject>,
            pub lodDataCount: i32,
        }
    }
}
