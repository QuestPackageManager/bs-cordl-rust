use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+TargetInformation")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "TargetInformation", feature = "Org+BouncyCastle+Asn1+X509+TargetInformation")]
    class TargetInformation: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub targets: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TargetInformation>;
            virtual(6) fn GetTargetsObjects() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::Targets>>>;
            ctor fn New_Asn1Sequence0(targets: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray2(targets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::Target>>>);
            ctor fn New_Targets1(targets: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Targets>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(targets: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray2(targets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::Target>>>) = ".ctor";
            inst fn _ctor_Targets1(targets: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Targets>) = ".ctor";
        }
    }
}
