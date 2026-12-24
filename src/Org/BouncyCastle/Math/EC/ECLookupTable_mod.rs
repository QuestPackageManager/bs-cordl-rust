use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+ECLookupTable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "ECLookupTable", feature = "Org+BouncyCastle+Math+EC+ECLookupTable")]
    interface ECLookupTable, contract = ECLookupTable_Methods {
        methods {
            virtual(1) fn Lookup(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(2) fn LookupVar(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(0) fn get_Size() -> i32;
        }
    }
}
