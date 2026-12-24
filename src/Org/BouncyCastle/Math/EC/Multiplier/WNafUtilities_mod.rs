use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "WNafUtilities", feature = "Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities")]
    class WNafUtilities: __il::Il2CppObject, contract = WNafUtilities_Methods {
        types {
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities+ConfigureBasepointCallback")]
            pub ConfigureBasepointCallback = crate::Org::BouncyCastle::Math::EC::Multiplier::WNafUtilities_ConfigureBasepointCallback;
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities+MapPointCallback")]
            pub MapPointCallback = crate::Org::BouncyCastle::Math::EC::Multiplier::WNafUtilities_MapPointCallback;
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities+PrecomputeCallback")]
            pub PrecomputeCallback = crate::Org::BouncyCastle::Math::EC::Multiplier::WNafUtilities_PrecomputeCallback;
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities+PrecomputeWithPointMapCallback")]
            pub PrecomputeWithPointMapCallback = crate::Org::BouncyCastle::Math::EC::Multiplier::WNafUtilities_PrecomputeWithPointMapCallback;
        }
        methods {
            static fn ConfigureBasepoint(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>);
            static fn GenerateCompactNaf(k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn GenerateCompactWindowNaf(width: i32, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn GenerateJsf(g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GenerateNaf(k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GenerateWindowNaf(width: i32, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetNafWeight(k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> i32;
            static fn GetWNafPreCompInfo_ECPoint0(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo> = "GetWNafPreCompInfo";
            static fn GetWNafPreCompInfo_PreCompInfo1(preCompInfo: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo> = "GetWNafPreCompInfo";
            static fn GetWindowSize_Il2CppArray2(bits: i32, windowSizeCutoffs: __il::Gc<__il::Il2CppArray<i32>>) -> i32 = "GetWindowSize";
            static fn GetWindowSize_Il2CppArray_i32_3(bits: i32, windowSizeCutoffs: __il::Gc<__il::Il2CppArray<i32>>, maxWidth: i32) -> i32 = "GetWindowSize";
            static fn GetWindowSize_i32_0(bits: i32) -> i32 = "GetWindowSize";
            static fn GetWindowSize_i32_1(bits: i32, maxWidth: i32) -> i32 = "GetWindowSize";
            static fn MapPointWithPrecomp(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, minWidth: i32, includeNegated: bool, pointMap: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPointMap>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New();
            static fn Precompute(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, minWidth: i32, includeNegated: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo>;
            static fn PrecomputeWithPointMap(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, pointMap: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPointMap>, fromWNaf: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo>, includeNegated: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo>;
            static fn ResizeTable(a: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, length: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>;
            static fn Trim_Il2CppArray_i32_0(a: __il::Gc<__il::Il2CppArray<u8>>, length: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "Trim";
            static fn Trim_Il2CppArray_i32_1(a: __il::Gc<__il::Il2CppArray<i32>>, length: i32) -> __il::Gc<__il::Il2CppArray<i32>> = "Trim";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities+ConfigureBasepointCallback"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "WNafUtilities/ConfigureBasepointCallback", feature = "Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities+ConfigureBasepointCallback")]
    class WNafUtilities_ConfigureBasepointCallback: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::IPreCompCallback,
        }
        fields {
            pub m_curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>,
            pub m_confWidth: i32,
        }
        methods {
            ctor fn New(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, confWidth: i32);
            inst fn Precompute(existing: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>;
            inst fn _ctor(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, confWidth: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities+MapPointCallback")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "WNafUtilities/MapPointCallback", feature = "Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities+MapPointCallback")]
    class WNafUtilities_MapPointCallback: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::IPreCompCallback,
        }
        fields {
            pub m_infoP: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo>,
            pub m_includeNegated: bool,
            pub m_pointMap: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPointMap>,
        }
        methods {
            ctor fn New(infoP: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo>, includeNegated: bool, pointMap: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPointMap>);
            inst fn Precompute(existing: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>;
            inst fn _ctor(infoP: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo>, includeNegated: bool, pointMap: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPointMap>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities+PrecomputeCallback")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "WNafUtilities/PrecomputeCallback", feature = "Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities+PrecomputeCallback")]
    class WNafUtilities_PrecomputeCallback: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::IPreCompCallback,
        }
        fields {
            pub m_p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
            pub m_minWidth: i32,
            pub m_includeNegated: bool,
        }
        methods {
            inst fn CheckExisting(existingWNaf: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo>, width: i32, reqPreCompLen: i32, includeNegated: bool) -> bool;
            inst fn CheckTable(table: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, reqLen: i32) -> bool;
            ctor fn New(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, minWidth: i32, includeNegated: bool);
            inst fn Precompute(existing: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>;
            inst fn _ctor(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, minWidth: i32, includeNegated: bool) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities+PrecomputeWithPointMapCallback"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "WNafUtilities/PrecomputeWithPointMapCallback", feature = "Org+BouncyCastle+Math+EC+Multiplier+WNafUtilities+PrecomputeWithPointMapCallback")]
    class WNafUtilities_PrecomputeWithPointMapCallback: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::IPreCompCallback,
        }
        fields {
            pub m_point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
            pub m_pointMap: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPointMap>,
            pub m_fromWNaf: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo>,
            pub m_includeNegated: bool,
        }
        methods {
            inst fn CheckExisting(existingWNaf: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo>, width: i32, reqPreCompLen: i32, includeNegated: bool) -> bool;
            inst fn CheckTable(table: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, reqLen: i32) -> bool;
            ctor fn New(point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, pointMap: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPointMap>, fromWNaf: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo>, includeNegated: bool);
            inst fn Precompute(existing: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>;
            inst fn _ctor(point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, pointMap: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPointMap>, fromWNaf: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo>, includeNegated: bool) = ".ctor";
        }
    }
}
