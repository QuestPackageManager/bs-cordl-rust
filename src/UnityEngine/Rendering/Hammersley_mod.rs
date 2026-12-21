use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Hammersley")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Hammersley", feature = "UnityEngine+Rendering+Hammersley")]
    class Hammersley: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq16")]
            pub Hammersley2dSeq16 = crate::UnityEngine::Rendering::Hammersley_Hammersley2dSeq16;
            #[cfg(feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq256")]
            pub Hammersley2dSeq256 = crate::UnityEngine::Rendering::Hammersley_Hammersley2dSeq256;
            #[cfg(feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq32")]
            pub Hammersley2dSeq32 = crate::UnityEngine::Rendering::Hammersley_Hammersley2dSeq32;
            #[cfg(feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq64")]
            pub Hammersley2dSeq64 = crate::UnityEngine::Rendering::Hammersley_Hammersley2dSeq64;
        }
        methods {
            static fn BindConstants_CommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cs: __il::Gc<crate::UnityEngine::ComputeShader>) = "BindConstants";
            static fn BindConstants_IComputeCommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::IComputeCommandBuffer>, cs: __il::Gc<crate::UnityEngine::ComputeShader>) = "BindConstants";
            static fn Initialize();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Hammersley+Hammersley2dSeq16")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Hammersley/Hammersley2dSeq16", feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq16")]
    struct Hammersley_Hammersley2dSeq16 {
        fields {
            pub hammersley2dSeq16: crate::UnityEngine::Rendering::Hammersley_Hammersley2dSeq16__hammersley2dSeq16_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq16+_hammersley2dSeq16_e__FixedBuffer")]
            pub _hammersley2dSeq16_e__FixedBuffer = crate::UnityEngine::Rendering::Hammersley_Hammersley2dSeq16__hammersley2dSeq16_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Hammersley+Hammersley2dSeq16+_hammersley2dSeq16_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Hammersley/Hammersley2dSeq16/<hammersley2dSeq16>e__FixedBuffer", feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq16+_hammersley2dSeq16_e__FixedBuffer")]
    struct Hammersley_Hammersley2dSeq16__hammersley2dSeq16_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<252, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Hammersley+Hammersley2dSeq256")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Hammersley/Hammersley2dSeq256", feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq256")]
    struct Hammersley_Hammersley2dSeq256 {
        fields {
            pub hammersley2dSeq256: crate::UnityEngine::Rendering::Hammersley_Hammersley2dSeq256__hammersley2dSeq256_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq256+_hammersley2dSeq256_e__FixedBuffer")]
            pub _hammersley2dSeq256_e__FixedBuffer = crate::UnityEngine::Rendering::Hammersley_Hammersley2dSeq256__hammersley2dSeq256_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Hammersley+Hammersley2dSeq256+_hammersley2dSeq256_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Hammersley/Hammersley2dSeq256/<hammersley2dSeq256>e__FixedBuffer", feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq256+_hammersley2dSeq256_e__FixedBuffer")]
    struct Hammersley_Hammersley2dSeq256__hammersley2dSeq256_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<4092, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Hammersley+Hammersley2dSeq32")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Hammersley/Hammersley2dSeq32", feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq32")]
    struct Hammersley_Hammersley2dSeq32 {
        fields {
            pub hammersley2dSeq32: crate::UnityEngine::Rendering::Hammersley_Hammersley2dSeq32__hammersley2dSeq32_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq32+_hammersley2dSeq32_e__FixedBuffer")]
            pub _hammersley2dSeq32_e__FixedBuffer = crate::UnityEngine::Rendering::Hammersley_Hammersley2dSeq32__hammersley2dSeq32_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Hammersley+Hammersley2dSeq32+_hammersley2dSeq32_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Hammersley/Hammersley2dSeq32/<hammersley2dSeq32>e__FixedBuffer", feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq32+_hammersley2dSeq32_e__FixedBuffer")]
    struct Hammersley_Hammersley2dSeq32__hammersley2dSeq32_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<508, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Hammersley+Hammersley2dSeq64")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Hammersley/Hammersley2dSeq64", feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq64")]
    struct Hammersley_Hammersley2dSeq64 {
        fields {
            pub hammersley2dSeq64: crate::UnityEngine::Rendering::Hammersley_Hammersley2dSeq64__hammersley2dSeq64_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq64+_hammersley2dSeq64_e__FixedBuffer")]
            pub _hammersley2dSeq64_e__FixedBuffer = crate::UnityEngine::Rendering::Hammersley_Hammersley2dSeq64__hammersley2dSeq64_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Hammersley+Hammersley2dSeq64+_hammersley2dSeq64_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Hammersley/Hammersley2dSeq64/<hammersley2dSeq64>e__FixedBuffer", feature = "UnityEngine+Rendering+Hammersley+Hammersley2dSeq64+_hammersley2dSeq64_e__FixedBuffer")]
    struct Hammersley_Hammersley2dSeq64__hammersley2dSeq64_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<1020, u8>,
        }
    }
}
