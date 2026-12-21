use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUInstanceComponentDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceComponentDesc", feature = "UnityEngine+Rendering+GPUInstanceComponentDesc")]
    struct GPUInstanceComponentDesc {
        fields {
            pub propertyID: i32,
            pub byteSize: i32,
            pub isOverriden: bool,
            pub isPerInstance: bool,
            pub instanceType: crate::UnityEngine::Rendering::InstanceType,
            pub componentGroup: crate::UnityEngine::Rendering::InstanceComponentGroup,
        }
        methods {
            inst fn _ctor(inPropertyID: i32, inByteSize: i32, inIsOverriden: bool, inPerInstance: bool, inInstanceType: crate::UnityEngine::Rendering::InstanceType, inComponentType: crate::UnityEngine::Rendering::InstanceComponentGroup) = ".ctor";
        }
    }
}
