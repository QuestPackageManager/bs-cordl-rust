use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+FixedArray3_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "FixedArray3`1", feature = "UnityEngine+ProBuilder+Poly2Tri+FixedArray3_1")]
    struct FixedArray3_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _0: T,
            pub _1: T,
            pub _2: T,
        }
        methods {
            inst fn Clear_0() = "Clear";
            inst fn Clear_T1(value: T) = "Clear";
            inst fn Contains(value: T) -> bool;
            inst fn Enumerate() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn IndexOf(value: T) -> i32;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn get_Item(index: i32) -> T;
            inst fn set_Item(index: i32, value: T);
        }
    }
}
