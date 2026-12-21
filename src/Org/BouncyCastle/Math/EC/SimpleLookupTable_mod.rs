use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+SimpleLookupTable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "SimpleLookupTable", feature = "Org+BouncyCastle+Math+EC+SimpleLookupTable")]
    class SimpleLookupTable: crate::Org::BouncyCastle::Math::EC::AbstractECLookupTable {
        fields {
            pub points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>,
        }
        methods {
            static fn Copy(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, off: i32, len: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>;
            virtual(7) fn Lookup(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(9) fn LookupVar(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, off: i32, len: i32);
            inst fn _ctor(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, off: i32, len: i32) = ".ctor";
            virtual(8) fn get_Size() -> i32;
        }
    }
}
