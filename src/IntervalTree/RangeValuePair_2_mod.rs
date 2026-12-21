use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IntervalTree+RangeValuePair_2")]
cordl_type! {
    #[il2cpp("IntervalTree", "RangeValuePair`2", feature = "IntervalTree+RangeValuePair_2")]
    struct RangeValuePair_2<TKey, TValue> {
        implements {
            crate::System::IEquatable_1<crate::IntervalTree::RangeValuePair_2<TKey, TValue>>,
        }
        fields {
            pub _From_k__BackingField: TKey,
            pub _To_k__BackingField: TKey,
            pub _Value_k__BackingField: TValue,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RangeValuePair_2_0(other: crate::IntervalTree::RangeValuePair_2<TKey, TValue>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(from: TKey, to: TKey, value: TValue) = ".ctor";
            inst fn get_From() -> TKey;
            inst fn get_To() -> TKey;
            inst fn get_Value() -> TValue;
            static fn op_Equality(left: crate::IntervalTree::RangeValuePair_2<TKey, TValue>, right: crate::IntervalTree::RangeValuePair_2<TKey, TValue>) -> bool;
            static fn op_Inequality(left: crate::IntervalTree::RangeValuePair_2<TKey, TValue>, right: crate::IntervalTree::RangeValuePair_2<TKey, TValue>) -> bool;
        }
    }
}
