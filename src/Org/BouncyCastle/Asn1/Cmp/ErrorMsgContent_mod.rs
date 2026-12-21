use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+ErrorMsgContent")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "ErrorMsgContent", feature = "Org+BouncyCastle+Asn1+Cmp+ErrorMsgContent")]
    class ErrorMsgContent: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub pkiStatusInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>,
            pub errorCode: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub errorDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::ErrorMsgContent>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_PkiStatusInfo1(pkiStatusInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>);
            ctor fn New_PkiStatusInfo_DerInteger_PkiFreeText2(pkiStatusInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>, errorCode: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, errorDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_PkiStatusInfo1(pkiStatusInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>) = ".ctor";
            inst fn _ctor_PkiStatusInfo_DerInteger_PkiFreeText2(pkiStatusInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>, errorCode: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, errorDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>) = ".ctor";
            virtual(7) fn get_ErrorCode() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            virtual(8) fn get_ErrorDetails() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>;
            virtual(6) fn get_PkiStatusInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>;
        }
    }
}
