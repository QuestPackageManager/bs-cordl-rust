use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeConstantRuntimeResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeConstantRuntimeResources", feature = "UnityEngine+Rendering+ProbeVolumeConstantRuntimeResources")]
    class ProbeVolumeConstantRuntimeResources: __il::Il2CppObject {
        consts {
            NB_SKY_PRECOMPUTED_DIRECTIONS: i32 = 255i32;
        }
        methods {
            static fn Cleanup();
            static fn GenerateSkyDirections() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            static fn GetRuntimeResources(rr: __il::ByRefMut<crate::UnityEngine::Rendering::ProbeReferenceVolume_RuntimeResources>);
            static fn GetSkySamplingDirections() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            static fn Initialize();
        }
    }
}
