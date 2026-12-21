use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+DistributionPointName")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "DistributionPointName", feature = "Org+BouncyCastle+Asn1+X509+DistributionPointName")]
    class DistributionPointName: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub name: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
            pub _cordl_type: i32,
        }
        consts {
            FullName: i32 = 0i32;
            NameRelativeToCrlIssuer: i32 = 1i32;
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPointName> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPointName> = "GetInstance";
            ctor fn New_Asn1TaggedObject2(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_GeneralNames1(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>);
            ctor fn New_i32_Asn1Encodable0(_cordl_type: i32, name: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Asn1TaggedObject2(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_GeneralNames1(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>) = ".ctor";
            inst fn _ctor_i32_Asn1Encodable0(_cordl_type: i32, name: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn appendObject(buf: __il::Gc<crate::System::Text::StringBuilder>, sep: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, val: __il::Gc<__il::Il2CppString>);
            inst fn get_Name() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            inst fn get_PointType() -> i32;
        }
    }
}
