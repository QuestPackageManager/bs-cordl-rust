use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+IX509AttributeCertificate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "IX509AttributeCertificate", feature = "Org+BouncyCastle+X509+IX509AttributeCertificate")]
    interface IX509AttributeCertificate, contract = IX509AttributeCertificate_Methods {
        implements {
            crate::Org::BouncyCastle::X509::IX509Extension,
        }
        methods {
            virtual(11) fn CheckValidity_0() = "CheckValidity";
            virtual(12) fn CheckValidity_DateTime1(date: crate::System::DateTime) = "CheckValidity";
            virtual(6) fn GetAttributes_0() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Attribute>>> = "GetAttributes";
            virtual(7) fn GetAttributes_Il2CppString1(oid: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Attribute>>> = "GetAttributes";
            virtual(15) fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn GetIssuerUniqueID() -> __il::Gc<__il::Il2CppArray<bool>>;
            virtual(13) fn GetSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn IsValid(date: crate::System::DateTime) -> bool;
            virtual(14) fn Verify(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            virtual(4) fn get_Holder() -> __il::Gc<crate::Org::BouncyCastle::X509::AttributeCertificateHolder>;
            virtual(9) fn get_IsValidNow() -> bool;
            virtual(5) fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::X509::AttributeCertificateIssuer>;
            virtual(3) fn get_NotAfter() -> crate::System::DateTime;
            virtual(2) fn get_NotBefore() -> crate::System::DateTime;
            virtual(1) fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(0) fn get_Version() -> i32;
        }
    }
}
