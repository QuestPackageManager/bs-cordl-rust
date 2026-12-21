use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKTexture")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKTexture", feature = "LIV+SDK+Unity+SDKTexture")]
    struct SDKTexture {
        fields {
            pub id: crate::LIV::SDK::Unity::TEXTURE_ID,
            pub texturePtr: crate::System::IntPtr,
            pub SharedHandle: crate::System::IntPtr,
            pub device: crate::LIV::SDK::Unity::TEXTURE_DEVICE,
            pub dummy: i32,
            pub _cordl_type: crate::LIV::SDK::Unity::TEXTURE_TYPE,
            pub format: crate::LIV::SDK::Unity::TEXTURE_FORMAT,
            pub colorSpace: crate::LIV::SDK::Unity::TEXTURE_COLOR_SPACE,
            pub width: i32,
            pub height: i32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_empty() -> crate::LIV::SDK::Unity::SDKTexture;
        }
    }
}
