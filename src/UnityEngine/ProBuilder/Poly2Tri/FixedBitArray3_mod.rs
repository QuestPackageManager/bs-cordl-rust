use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+FixedBitArray3")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "FixedBitArray3", feature = "UnityEngine+ProBuilder+Poly2Tri+FixedBitArray3")]
    struct FixedBitArray3 {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<bool>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _0: bool,
            pub _1: bool,
            pub _2: bool,
        }
        methods {
            inst fn Clear_0() = "Clear";
            inst fn Clear__cordl_bool1(value: bool) = "Clear";
            inst fn Contains(value: bool) -> bool;
            inst fn Enumerate() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<bool>>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<bool>>;
            inst fn IndexOf(value: bool) -> i32;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn get_Item(index: i32) -> bool;
            inst fn set_Item(index: i32, value: bool);
        }
    }
}
