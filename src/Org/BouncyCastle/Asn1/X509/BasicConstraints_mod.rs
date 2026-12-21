use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+BasicConstraints")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "BasicConstraints", feature = "Org+BouncyCastle+Asn1+X509+BasicConstraints")]
    class BasicConstraints: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub cA: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>,
            pub pathLenConstraint: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn FromExtensions(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::BasicConstraints>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::BasicConstraints> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::BasicConstraints> = "GetInstance";
            inst fn IsCA() -> bool;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New__cordl_bool1(cA: bool);
            ctor fn New_i32_2(pathLenConstraint: i32);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor__cordl_bool1(cA: bool) = ".ctor";
            inst fn _ctor_i32_2(pathLenConstraint: i32) = ".ctor";
            inst fn get_PathLenConstraint() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
