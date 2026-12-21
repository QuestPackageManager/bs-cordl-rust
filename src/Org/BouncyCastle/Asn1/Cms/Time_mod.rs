use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+Time")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "Time", feature = "Org+BouncyCastle+Asn1+Cms+Time")]
    class Time: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub _cordl_time: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Time> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Time> = "GetInstance";
            ctor fn New_Asn1Object0(_cordl_time: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>);
            ctor fn New_DateTime1(date: crate::System::DateTime);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Object0(_cordl_time: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) = ".ctor";
            inst fn _ctor_DateTime1(date: crate::System::DateTime) = ".ctor";
            inst fn get_Date() -> crate::System::DateTime;
            inst fn get_TimeString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
