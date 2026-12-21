use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceNumInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceNumInfo", feature = "UnityEngine+Rendering+InstanceNumInfo")]
    struct InstanceNumInfo {
        fields {
            pub InstanceNums: crate::UnityEngine::Rendering::InstanceNumInfo__InstanceNums_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+InstanceNumInfo+_InstanceNums_e__FixedBuffer")]
            pub _InstanceNums_e__FixedBuffer = crate::UnityEngine::Rendering::InstanceNumInfo__InstanceNums_e__FixedBuffer;
        }
        methods {
            inst fn GetInstanceNum(_cordl_type: crate::UnityEngine::Rendering::InstanceType) -> i32;
            inst fn GetInstanceNumIncludingChildren(_cordl_type: crate::UnityEngine::Rendering::InstanceType) -> i32;
            inst fn GetTotalInstanceNum() -> i32;
            inst fn InitDefault();
            inst fn _ctor_InstanceType0(_cordl_type: crate::UnityEngine::Rendering::InstanceType, instanceNum: i32) = ".ctor";
            inst fn _ctor_i32_1(meshRendererNum: i32, speedTreeNum: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceNumInfo+_InstanceNums_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceNumInfo/<InstanceNums>e__FixedBuffer", feature = "UnityEngine+Rendering+InstanceNumInfo+_InstanceNums_e__FixedBuffer")]
    struct InstanceNumInfo__InstanceNums_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: i32,
            __cordl_padding: crate::__cordl::Padding<4, u8>,
        }
    }
}
