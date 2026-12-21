use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+FixedPointPreCompInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "FixedPointPreCompInfo", feature = "Org+BouncyCastle+Math+EC+Multiplier+FixedPointPreCompInfo")]
    class FixedPointPreCompInfo: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo,
        }
        fields {
            pub m_offset: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
            pub m_lookupTable: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECLookupTable>,
            pub m_width: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_LookupTable() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECLookupTable>;
            virtual(6) fn get_Offset() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(8) fn get_Width() -> i32;
            virtual(5) fn set_LookupTable(value: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECLookupTable>);
            virtual(7) fn set_Offset(value: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>);
            virtual(9) fn set_Width(value: i32);
        }
    }
}
