use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRKtxTexture")]
cordl_type! {
    #[il2cpp("", "OVRKtxTexture", feature = "OVRKtxTexture")]
    class OVRKtxTexture: __il::Il2CppObject {
        consts {
            KTX_TTF_ASTC_4x4_RGBA: u32 = 10u32;
            KTX_TTF_BC7_RGBA: u32 = 6u32;
        }
        methods {
            static fn Load(data: __il::Gc<__il::Il2CppArray<u8>>, ktxData: __il::ByRefMut<crate::GlobalNamespace::OVRTextureData>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
