use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509KeyUsage")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509KeyUsage", feature = "Org+BouncyCastle+X509+X509KeyUsage")]
    class X509KeyUsage: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub usage: i32,
        }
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
            ctor fn New(usage: i32);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(usage: i32) = ".ctor";
        }
    }
}
