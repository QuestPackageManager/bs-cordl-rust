use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+AbstractECLookupTable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "AbstractECLookupTable", feature = "Org+BouncyCastle+Math+EC+AbstractECLookupTable")]
    class AbstractECLookupTable: __il::Il2CppObject, contract = AbstractECLookupTable_Methods {
        implements {
            crate::Org::BouncyCastle::Math::EC::ECLookupTable,
        }
        methods {
            abstract(7) fn Lookup(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(9) fn LookupVar(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(8) fn get_Size() -> i32;
        }
    }
}
