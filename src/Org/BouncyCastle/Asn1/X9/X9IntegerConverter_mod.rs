use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+X9IntegerConverter")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "X9IntegerConverter", feature = "Org+BouncyCastle+Asn1+X9+X9IntegerConverter")]
    class X9IntegerConverter: __il::Il2CppObject, contract = X9IntegerConverter_Methods {
        methods {
            static fn GetByteLength_ECCurve1(c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>) -> i32 = "GetByteLength";
            static fn GetByteLength_ECFieldElement0(fe: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> i32 = "GetByteLength";
            static fn IntegerToBytes(s: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, qLength: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
