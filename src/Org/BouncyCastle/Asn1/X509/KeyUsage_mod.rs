use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+KeyUsage")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "KeyUsage", feature = "Org+BouncyCastle+Asn1+X509+KeyUsage")]
    class KeyUsage: crate::Org::BouncyCastle::Asn1::DerBitString {
        consts {
            CrlSign: i32 = 2i32;
            DataEncipherment: i32 = 16i32;
            DecipherOnly: i32 = 32768i32;
            DigitalSignature: i32 = 128i32;
            EncipherOnly: i32 = 1i32;
            KeyAgreement: i32 = 8i32;
            KeyCertSign: i32 = 4i32;
            KeyEncipherment: i32 = 32i32;
            NonRepudiation: i32 = 64i32;
        }
        methods {
            static fn FromExtensions(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::KeyUsage>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::KeyUsage>;
            ctor fn New_DerBitString1(usage: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            ctor fn New_i32_0(usage: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_DerBitString1(usage: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            inst fn _ctor_i32_0(usage: i32) = ".ctor";
        }
    }
}
