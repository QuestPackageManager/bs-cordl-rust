use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+MacUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "MacUtilities", feature = "Org+BouncyCastle+Security+MacUtilities")]
    class MacUtilities: __il::Il2CppObject {
        methods {
            static fn CalculateMac(algorithm: __il::Gc<__il::Il2CppString>, cp: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn DoFinal_IMac0(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>) -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            static fn DoFinal_Il2CppArray1(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            static fn GetAlgorithmName(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetMac_DerObjectIdentifier0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IMac> = "GetMac";
            static fn GetMac_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IMac> = "GetMac";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
