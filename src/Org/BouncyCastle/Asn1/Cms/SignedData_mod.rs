use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+SignedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "SignedData", feature = "Org+BouncyCastle+Asn1+Cms+SignedData")]
    class SignedData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub digestAlgorithms: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>,
            pub certificates: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub signerInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub certsBer: bool,
            pub crlsBer: bool,
        }
        methods {
            inst fn CalculateVersion(contentOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, signerInfs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn CheckForVersion3(signerInfs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) -> bool;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignedData>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Asn1Set_ContentInfo_Asn1Set_Asn1Set_Asn1Set0(digestAlgorithms: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>, certificates: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, signerInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Asn1Set_ContentInfo_Asn1Set_Asn1Set_Asn1Set0(digestAlgorithms: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>, certificates: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, signerInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn get_CRLs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_Certificates() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_DigestAlgorithms() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_EncapContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>;
            inst fn get_SignerInfos() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
