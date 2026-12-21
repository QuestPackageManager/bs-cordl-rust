use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PkiFailureInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PkiFailureInfo", feature = "Org+BouncyCastle+Asn1+Cmp+PkiFailureInfo")]
    class PkiFailureInfo: crate::Org::BouncyCastle::Asn1::DerBitString {
        consts {
            AddInfoNotAvailable: i32 = 4194304i32;
            BadAlg: i32 = 128i32;
            BadCertId: i32 = 8i32;
            BadCertTemplate: i32 = 1048576i32;
            BadDataFormat: i32 = 4i32;
            BadMessageCheck: i32 = 64i32;
            BadPop: i32 = 16384i32;
            BadRecipientNonce: i32 = 1024i32;
            BadRequest: i32 = 32i32;
            BadSenderNonce: i32 = 2097152i32;
            BadTime: i32 = 16i32;
            CertConfirmed: i32 = 4096i32;
            CertRevoked: i32 = 8192i32;
            DuplicateCertReq: i32 = 536870912i32;
            IncorrectData: i32 = 1i32;
            MissingTimeStamp: i32 = 32768i32;
            NotAuthorized: i32 = 65536i32;
            SignerNotTrusted: i32 = 524288i32;
            SystemFailure: i32 = 1073741824i32;
            SystemUnavail: i32 = -2147483648i32;
            TimeNotAvailable: i32 = 512i32;
            TransactionIdInUse: i32 = 262144i32;
            UnacceptedExtension: i32 = 8388608i32;
            UnacceptedPolicy: i32 = 256i32;
            UnsupportedVersion: i32 = 131072i32;
            WrongAuthority: i32 = 2i32;
            WrongIntegrity: i32 = 2048i32;
        }
        methods {
            ctor fn New_DerBitString1(info: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            ctor fn New_i32_0(info: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_DerBitString1(info: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            inst fn _ctor_i32_0(info: i32) = ".ctor";
        }
    }
}
