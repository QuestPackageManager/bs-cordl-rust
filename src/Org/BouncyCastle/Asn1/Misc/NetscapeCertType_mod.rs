use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Misc+NetscapeCertType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Misc", "NetscapeCertType", feature = "Org+BouncyCastle+Asn1+Misc+NetscapeCertType")]
    class NetscapeCertType: crate::Org::BouncyCastle::Asn1::DerBitString {
        consts {
            ObjectSigning: i32 = 16i32;
            ObjectSigningCA: i32 = 1i32;
            Reserved: i32 = 8i32;
            Smime: i32 = 32i32;
            SmimeCA: i32 = 2i32;
            SslCA: i32 = 4i32;
            SslClient: i32 = 128i32;
            SslServer: i32 = 64i32;
        }
        methods {
            ctor fn New_DerBitString1(usage: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            ctor fn New_i32_0(usage: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_DerBitString1(usage: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            inst fn _ctor_i32_0(usage: i32) = ".ctor";
        }
    }
}
