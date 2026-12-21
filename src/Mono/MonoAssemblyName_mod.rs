use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+MonoAssemblyName")]
cordl_type! {
    #[il2cpp("Mono", "MonoAssemblyName", feature = "Mono+MonoAssemblyName")]
    struct MonoAssemblyName {
        fields {
            pub name: crate::System::IntPtr,
            pub culture: crate::System::IntPtr,
            pub hash_value: crate::System::IntPtr,
            pub public_key: crate::System::IntPtr,
            pub public_key_token: crate::Mono::MonoAssemblyName__public_key_token_e__FixedBuffer,
            pub hash_alg: u32,
            pub hash_len: u32,
            pub flags: u32,
            pub major: u16,
            pub minor: u16,
            pub build: u16,
            pub revision: u16,
            pub arch: u16,
        }
        types {
            #[cfg(feature = "Mono+MonoAssemblyName+_public_key_token_e__FixedBuffer")]
            pub _public_key_token_e__FixedBuffer = crate::Mono::MonoAssemblyName__public_key_token_e__FixedBuffer;
        }
    }
}
#[cfg(feature = "cordl_class_Mono+MonoAssemblyName+_public_key_token_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("Mono", "MonoAssemblyName/<public_key_token>e__FixedBuffer", feature = "Mono+MonoAssemblyName+_public_key_token_e__FixedBuffer")]
    struct MonoAssemblyName__public_key_token_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<16, u8>,
        }
    }
}
