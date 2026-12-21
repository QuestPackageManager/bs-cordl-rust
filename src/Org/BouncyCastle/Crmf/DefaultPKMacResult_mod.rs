use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+DefaultPKMacResult")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "DefaultPKMacResult", feature = "Org+BouncyCastle+Crmf+DefaultPKMacResult")]
    class DefaultPKMacResult: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockResult,
        }
        fields {
            pub mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
        }
        methods {
            inst fn Collect_0() -> __il::Gc<__il::Il2CppArray<u8>> = "Collect";
            inst fn Collect_Il2CppArray_i32_1(sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) -> i32 = "Collect";
            ctor fn New(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>);
            inst fn _ctor(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>) = ".ctor";
        }
    }
}
