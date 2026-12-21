use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+Features")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "Features", feature = "Org+BouncyCastle+Bcpg+Sig+Features")]
    class Features: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            static fn FeatureToByteArray(feature: u8) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_u8_1(critical: bool, feature: u8);
            inst fn SetSupportsFeature(feature: u8, support: bool);
            inst fn SupportsFeature(feature: u8) -> bool;
            inst fn _ctor__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_u8_1(critical: bool, feature: u8) = ".ctor";
            inst fn get_SupportsModificationDetection() -> bool;
        }
    }
}
