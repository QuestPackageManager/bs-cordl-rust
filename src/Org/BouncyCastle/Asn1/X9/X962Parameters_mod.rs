use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+X962Parameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "X962Parameters", feature = "Org+BouncyCastle+Asn1+X9+X962Parameters")]
    class X962Parameters: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub _params: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X962Parameters>;
            ctor fn New_Asn1Null2(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Null>);
            ctor fn New_Asn1Object3(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>);
            ctor fn New_DerObjectIdentifier1(namedCurve: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_X9ECParameters0(ecParameters: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Null2(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Null>) = ".ctor";
            inst fn _ctor_Asn1Object3(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier1(namedCurve: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_X9ECParameters0(ecParameters: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>) = ".ctor";
            inst fn get_IsImplicitlyCA() -> bool;
            inst fn get_IsNamedCurve() -> bool;
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
        }
    }
}
