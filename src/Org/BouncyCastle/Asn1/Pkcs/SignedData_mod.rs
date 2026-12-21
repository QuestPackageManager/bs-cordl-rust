use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+SignedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "SignedData", feature = "Org+BouncyCastle+Asn1+Pkcs+SignedData")]
    class SignedData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub digestAlgorithms: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>,
            pub certificates: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub signerInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::SignedData>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerInteger_Asn1Set_ContentInfo_Asn1Set_Asn1Set_Asn1Set0(_version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, _digestAlgorithms: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, _contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>, _certificates: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, _crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, _signerInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerInteger_Asn1Set_ContentInfo_Asn1Set_Asn1Set_Asn1Set0(_version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, _digestAlgorithms: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, _contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>, _certificates: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, _crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, _signerInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn get_Certificates() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_ContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>;
            inst fn get_Crls() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_DigestAlgorithms() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_SignerInfos() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
