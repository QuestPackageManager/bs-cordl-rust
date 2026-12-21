use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+Target")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "Target", feature = "Org+BouncyCastle+Asn1+X509+Target")]
    class Target: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub targetName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub targetGroup: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Asn1+X509+Target+Choice")]
            pub Choice = crate::Org::BouncyCastle::Asn1::X509::Target_Choice;
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Target>;
            ctor fn New_Asn1TaggedObject0(tagObj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_Target_Choice_GeneralName1(_cordl_type: crate::Org::BouncyCastle::Asn1::X509::Target_Choice, name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1TaggedObject0(tagObj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_Target_Choice_GeneralName1(_cordl_type: crate::Org::BouncyCastle::Asn1::X509::Target_Choice, name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            virtual(6) fn get_TargetGroup() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            virtual(7) fn get_TargetName() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+Target+Choice")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "Target/Choice")]
    enum Target_Choice: i32 {
        Group = 1i32,
        Name = 0i32,
    }
}
