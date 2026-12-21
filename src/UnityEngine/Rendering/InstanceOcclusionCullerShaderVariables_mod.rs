use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceOcclusionCullerShaderVariables")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceOcclusionCullerShaderVariables", feature = "UnityEngine+Rendering+InstanceOcclusionCullerShaderVariables")]
    struct InstanceOcclusionCullerShaderVariables {
        fields {
            pub _DrawInfoAllocIndex: u32,
            pub _DrawInfoCount: u32,
            pub _InstanceInfoAllocIndex: u32,
            pub _InstanceInfoCount: u32,
            pub _BoundingSphereInstanceDataAddress: i32,
            pub _DebugCounterIndex: i32,
            pub _InstanceMultiplierShift: i32,
            pub _InstanceOcclusionCullerPad0: i32,
        }
    }
}
